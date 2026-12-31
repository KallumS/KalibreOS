//! Putting KalibreOS onto a drive.
//!
//! The same system that runs from the thumb stick is copied over: nothing is
//! downloaded, and what was tried is what's installed. The drive is encrypted
//! (LUKS2); its key is kept by the computer's own security chip (TPM 2) when
//! it has one, and the password opens it when it hasn't, or in another machine.

use kos_bus::{Fault, Result};
use serde_json::{json, Value};

pub struct Step {
    pub say: &'static str,
    pub program: &'static str,
    pub args: Vec<String>,
    /// What it reads: the password, never on a command line others can see.
    pub password: bool,
    /// The install is still good without it.
    pub optional: bool,
}

/// The type every Linux root partition for this processor has: what lets the
/// same system find its own drive, stick or internal, without being told.
const ROOT: &str = "4F68BCE3-E8CD-4DB1-96E7-FBCAF984B709";
const ESP: &str = "C12A7328-F81F-11D2-BA4B-00A0C93EC93B";
pub const AT: &str = "/mnt/kalibre";

fn part(disk: &str, n: u32) -> String {
    let digit = disk.ends_with(|c: char| c.is_ascii_digit());
    format!("{disk}{}{n}", if digit { "p" } else { "" })
}

pub fn plan(disk: &str, system: &str, tpm: bool) -> Vec<Step> {
    let (esp, root) = (part(disk, 1), part(disk, 2));
    let mut steps = vec![];
    let mut step = |say, program, args: &[&str], password, optional| {
        steps.push(Step { say, program, args: args.iter().map(|a| a.to_string()).collect(), password, optional });
    };
    step("Clearing the drive", "wipefs", &["--all", "--force", disk], false, false);
    step(
        "Clearing the drive",
        "sgdisk",
        &["--zap-all", "--new=1:0:+1G", &format!("--typecode=1:{ESP}"), "--change-name=1:KALIBRE-BOOT", "--new=2:0:0", &format!("--typecode=2:{ROOT}"), "--change-name=2:KALIBRE", disk],
        false,
        false,
    );
    step("Clearing the drive", "udevadm", &["settle"], false, false);
    step("Encrypting the drive", "cryptsetup", &["luksFormat", "--batch-mode", "--type=luks2", "--key-file=-", "--label=KALIBRE", &root], true, false);
    step("Encrypting the drive", "cryptsetup", &["open", "--key-file=-", "--allow-discards", &root, "kalibre-new"], true, false);
    if tpm {
        // Tied to this computer having Secure Boot as it is now (PCR 7).
        step("Giving the security chip the key", "systemd-cryptenroll", &["--tpm2-device=auto", "--tpm2-pcrs=7", "--unlock-key-file=/dev/stdin", &root], true, true);
    }
    step("Making room", "mkfs.fat", &["-F32", "-n", "KALIBREBOOT", &esp], false, false);
    step("Making room", "mkfs.btrfs", &["--force", "--label", "KALIBRE", "/dev/mapper/kalibre-new"], false, false);
    step("Making room", "mkdir", &["-p", AT], false, false);
    step("Making room", "mount", &["-o", "compress=zstd:1,noatime", "/dev/mapper/kalibre-new", AT], false, false);
    step("Making room", "mkdir", &["-p", &format!("{AT}/boot")], false, false);
    step("Making room", "mount", &["-o", "umask=0077", &esp, &format!("{AT}/boot")], false, false);
    // From this system alone: no network is asked, or needed.
    step("Copying KalibreOS", "nix", &["copy", "--offline", "--no-check-sigs", "--to", AT, system], false, false);
    step("Making it start by itself", "nixos-install", &["--root", AT, "--system", system, "--no-root-passwd", "--no-channel-copy"], false, false);
    step("Finishing", "sync", &[], false, false);
    steps
}

/// How the drives are asked for: as a tree, so each says what's on it.
pub const LSBLK: [&str; 5] = ["--json", "--bytes", "--tree=PATH", "--output", "PATH,TYPE,SIZE,RO,RM,TRAN,MODEL,SERIAL,WWN,DISK-SEQ,LABEL,MOUNTPOINTS"];

/// Which drive this is, whatever it's called today. “/dev/sdb” is only a
/// place: take one drive out, put another in, and the second gets the first's.
/// The serial number and WWN are the drive's own. Some sticks have neither, so
/// there's also the number Linux gives each drive as it's plugged in, never
/// used twice before the computer restarts.
fn identity(d: &Value) -> String {
    json!([d["path"], d["wwn"], d["serial"], d["disk-seq"], d["model"], d["size"]]).to_string()
}

/// Anything on it that's in use, all the way down: a folder, or swap.
fn mounted(d: &Value, what: &dyn Fn(&str) -> bool) -> bool {
    let here = |m: &Value| m.as_str().is_some_and(|m| !m.is_empty() && what(m));
    here(&d["mountpoint"]) || d["mountpoints"].as_array().is_some_and(|m| m.iter().any(here)) || d["children"].as_array().is_some_and(|c| c.iter().any(|c| mounted(c, what)))
}

/// Drives KalibreOS could go on. The one it's running from isn't offered; if
/// it can't be told which that is, none are. One that's in use for something
/// else is shown, and says so, but `check` refuses it.
pub fn drives(lsblk: &Value) -> Vec<Value> {
    let ours = |d: &Value| mounted(d, &|m| m == "/" || m == "/boot" || m == "/nix/store");
    let all = lsblk["blockdevices"].as_array().cloned().unwrap_or_default();
    if !all.iter().any(|d| d["type"] == "disk" && ours(d)) {
        return vec![];
    }
    all.iter()
        .filter(|d| d["type"] == "disk" && !d["path"].as_str().unwrap_or("").starts_with("/dev/zram") && d["ro"] != json!(true) && d["size"].as_u64().unwrap_or(0) >= 16_000_000_000 && !ours(d))
        .map(|d| {
            let model = d["model"].as_str().unwrap_or("").trim();
            json!({"id": identity(d), "in_use": mounted(d, &|_| true), "serial": d["serial"].as_str().map(str::trim).filter(|s| !s.is_empty()),
                   "path": d["path"], "name": if model.is_empty() { "Drive" } else { model }, "size": d["size"], "removable": d["rm"], "bus": d["tran"],
                   "holds": d["children"].as_array().into_iter().flatten().filter_map(|c| c["label"].as_str()).collect::<Vec<_>>()})
        })
        .collect()
}

/// The drive that was chosen, if it's still there and nothing is using it.
pub fn find<'a>(id: &str, drives: &'a [Value]) -> Result<&'a Value> {
    let d = drives.iter().find(|d| d["id"] == json!(id)).ok_or("That drive isn’t there any more, so nothing was erased. Choose a drive from the list.")?;
    if d["in_use"] != json!(false) {
        return Err(in_use(d));
    }
    Ok(d)
}

pub fn in_use(d: &Value) -> Fault {
    Fault(format!("“{}” is in use, so nothing was erased. Restart the computer, then try again.", d["name"].as_str().unwrap_or("The drive")))
}

/// Said before anything is touched.
pub fn check(password: &str, name: &str) -> Result<()> {
    if password.chars().count() < 8 {
        return Err("The password needs at least 8 characters. It’s what keeps your work yours.".into());
    }
    if password.contains(['\n', '\0', ':']) {
        return Err("The password can’t have a colon or a new line in it.".into());
    }
    if name.trim().is_empty() || name.contains([':', '\n', ',']) {
        return Err("Type your name, without colons or commas.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_offers_the_drive_its_running_from() {
        let l = json!({"blockdevices": [
            {"path": "/dev/sda", "type": "disk", "size": 64_000_000_000u64, "ro": false, "children": [{"mountpoints": ["/boot"]}, {"mountpoints": ["/"]}]},
            {"path": "/dev/nvme0n1", "type": "disk", "size": 512_000_000_000u64, "ro": false, "model": "Fast One ", "children": [{"label": "Windows", "mountpoints": [null]}]},
            {"path": "/dev/sdb", "type": "disk", "size": 4_000_000_000u64, "ro": false},
            {"path": "/dev/sr0", "type": "rom", "size": 64_000_000_000u64}]});
        let d = drives(&l);
        assert_eq!(d.len(), 1);
        assert_eq!((d[0]["name"].as_str(), d[0]["holds"][0].as_str()), (Some("Fast One"), Some("Windows")));
        assert_eq!(find(d[0]["id"].as_str().unwrap(), &d).unwrap()["path"], "/dev/nvme0n1");
        assert!(find("/dev/sda", &d).is_err());
        assert!(check("long enough", "Kallum").is_ok());
        assert!(check("short", "Kallum").is_err());
        // As lsblk gives it when it isn't asked for a tree: nothing says which
        // drive "/" is on, so nothing can be offered. (The stick once was.)
        let flat = json!({"blockdevices": [
            {"path": "/dev/sda", "type": "disk", "size": 25_769_803_776u64, "ro": false, "model": "QEMU HARDDISK", "mountpoints": [null]},
            {"path": "/dev/sda1", "type": "part", "size": 1_073_741_824u64, "ro": false, "mountpoints": ["/boot"]},
            {"path": "/dev/sda2", "type": "part", "size": 24_694_992_896u64, "ro": false, "mountpoints": ["/"]},
            {"path": "/dev/nvme0n1", "type": "disk", "size": 25_769_803_776u64, "ro": false, "mountpoints": [null]}]});
        assert_eq!(drives(&flat), Vec::<Value>::new());
        assert!(LSBLK.contains(&"--tree=PATH"));
    }

    /// The stick it's running from, and one more drive.
    fn with(drive: Value) -> Vec<Value> {
        drives(&json!({"blockdevices": [{"path": "/dev/sda", "type": "disk", "size": 64_000_000_000u64, "children": [{"mountpoints": ["/"]}]}, drive]}))
    }

    #[test]
    fn another_drive_in_the_same_place_isnt_the_one_chosen() {
        let drive = |serial: Value, seq: u64| with(json!({"path": "/dev/sdb", "type": "disk", "size": 64_000_000_000u64, "ro": false, "model": "Stick", "serial": serial, "wwn": null, "disk-seq": seq}));
        let chosen = drive(json!("AAA"), 9);
        let id = chosen[0]["id"].as_str().unwrap();
        assert_eq!(chosen[0]["serial"], "AAA");
        assert!(find(id, &chosen).is_ok());
        assert!(find(id, &drive(json!("BBB"), 9)).is_err());
        assert!(find(id, &[]).is_err());
        // Two of the cheapest sticks, alike in everything they say.
        let chosen = drive(Value::Null, 9);
        assert!(find(chosen[0]["id"].as_str().unwrap(), &drive(Value::Null, 10)).is_err());
        // Its place alone was once enough.
        assert!(find("/dev/sdb", &chosen).is_err());
    }

    #[test]
    fn a_drive_in_use_is_never_erased() {
        for at in ["/run/media/me/Takes", "[SWAP]"] {
            // As it is, and behind encryption.
            for children in [json!([{"mountpoints": [null, at]}]), json!([{"mountpoints": [null], "children": [{"mountpoints": [at]}]}])] {
                let d = with(json!({"path": "/dev/sdb", "type": "disk", "size": 64_000_000_000u64, "ro": false, "model": "Takes", "children": children}));
                assert_eq!(d[0]["in_use"], true, "{at}");
                assert!(find(d[0]["id"].as_str().unwrap(), &d).unwrap_err().0.contains("is in use"));
            }
        }
    }

    #[test]
    fn lsblk_can_say_all_thats_asked_of_it() {
        if kos_bus::on_path("lsblk") {
            // With nothing to list it may still complain; not of what's asked.
            if let Err(e) = kos_bus::run("lsblk", &LSBLK) {
                assert!(!e.0.contains("column") && !e.0.contains("option"), "{e}");
            }
        }
    }

    #[test]
    fn everything_is_copied_before_its_made_to_start() {
        let p = plan("/dev/sdb", "/nix/store/x", false);
        let at = |program| p.iter().position(|s| s.program == program).unwrap();
        assert!(at("nix") < at("nixos-install"));
        assert!(p[at("nix")].args.contains(&"--offline".to_string()));
    }

    #[test]
    fn the_password_is_never_on_a_command_line() {
        let p = plan("/dev/nvme0n1", "/nix/store/x-system", true);
        assert!(p.iter().any(|s| s.program == "cryptsetup" && s.password && s.args.contains(&"/dev/nvme0n1p2".to_string())));
        assert!(p.iter().filter(|s| s.password).all(|s| s.args.iter().any(|a| a.contains("key-file"))));
        assert!(plan("/dev/sdb", "/nix/store/x", false).iter().all(|s| s.program != "systemd-cryptenroll"));
        assert_eq!(part("/dev/sdb", 2), "/dev/sdb2");
    }
}
