//! kos-system: the few things that need the whole computer's trust.
//!
//! Updating, going back, installing, turning off. It is the only part of
//! KalibreOS's own that runs as the administrator, so it is kept small and
//! does only what's listed in `call`. Only the person at the desk may ask.

mod install;
mod reach;
mod release;

use kos_bus::{run, text, Fault, Hub, Peer, Result, Service};
use release::Release;
use serde_json::{json, Value};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const PROFILE: &str = "/nix/var/nix/profiles/system";
const UPDATES: &str = "/var/cache/kalibre";

struct System {
    busy: Mutex<Option<String>>,
    hub: Hub,
}

/// About this build, from the image: {"build", "revision", "updates", "key"}.
fn about() -> Value {
    kos_bus::read_json(Path::new("/etc/kalibre/build.json")).unwrap_or(json!({"build": 0}))
}

fn fetch(url: &str, to: &Path) -> Result<()> {
    run("curl", &["--fail", "--silent", "--show-error", "--location", "--proto", "=https", "--proto-redir", "=https", "--output", &to.to_string_lossy(), url]).map(|_| ())
}

impl System {
    fn progress(&self, say: &str, part: f64) {
        *self.busy.lock().unwrap() = if part < 1.0 { Some(say.into()) } else { None };
        self.hub.tell("progress", json!({"say": say, "part": part}));
    }

    /// One long job at a time.
    fn begin(&self, say: &str) -> Result<()> {
        let mut b = self.busy.lock().unwrap();
        if let Some(b) = b.as_ref() {
            return Err(Fault(format!("KalibreOS is busy: {b}. Wait for it to finish.")));
        }
        *b = Some(say.into());
        Ok(())
    }

    fn check(&self) -> Result<Release> {
        let a = about();
        let key = a["key"].as_str().filter(|k| !k.is_empty()).ok_or("This build has no key to prove updates with, so it can’t update itself. Install a released build to get updates.")?;
        let from = a["updates"].as_str().ok_or("This build doesn’t know where its updates are.")?;
        std::fs::create_dir_all(UPDATES)?;
        let (json, sig) = (Path::new(UPDATES).join("release.json"), Path::new(UPDATES).join("release.json.sig"));
        fetch(&format!("{from}/release.json"), &json).map_err(|_| Fault("The updates couldn’t be reached. Check the network, then try again.".into()))?;
        fetch(&format!("{from}/release.json.sig"), &sig).map_err(|_| Fault("The update has no signature, so it was left alone.".into()))?;
        release::prove(&std::fs::read(json)?, &std::fs::read_to_string(sig)?, key, a["build"].as_u64().unwrap_or(0))
    }

    /// Gets one piece of an update and proves it's the one that was signed for.
    fn piece(&self, from: &str, p: &release::Part) -> Result<PathBuf> {
        let f = Path::new(UPDATES).join(&p.name);
        let good = |f: &Path| release::fingerprint(f).is_ok_and(|h| h == p.sha256);
        if !good(&f) {
            fetch(&format!("{from}/{}", p.name), &f)?;
        }
        if !good(&f) {
            let _ = std::fs::remove_file(&f);
            return Err("Part of the update arrived damaged, so none of it was used. Try again.".into());
        }
        Ok(f)
    }

    fn update(&self) -> Result<Value> {
        let r = self.check()?;
        let from = about()["updates"].as_str().unwrap_or("").to_string();
        // Every part is proved before the first is used.
        let mut files = vec![];
        for (i, p) in r.parts.iter().enumerate() {
            self.progress("Getting the update", i as f64 / r.parts.len() as f64 * 0.4);
            files.push(self.piece(&from, p)?);
        }
        let list = self.piece(&from, &r.shared)?;
        // What it shares with NixOS comes from there, and Nix proves it by its signatures.
        let shared = std::fs::read_to_string(&list)?;
        let shared: Vec<&str> = shared.lines().collect();
        if !shared.iter().all(|p| release::in_store(p)) {
            return Err("This update names files it shouldn’t, so it was left alone.".into());
        }
        for (i, some) in shared.chunks(200).enumerate() {
            self.progress("Getting the update", 0.4 + 0.4 * (i * 200) as f64 / shared.len() as f64);
            run("nix-store", &[&["--realise"], some].concat())?;
        }
        self.progress("Putting the update in place", 0.8);
        let mut import = Command::new("sh")
            .args(["-c", "zstd --decompress --stdout | nix-store --import"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()?;
        {
            let mut to = import.stdin.take().ok_or("The update couldn’t be unpacked.")?;
            for f in &files {
                std::io::copy(&mut std::fs::File::open(f)?, &mut to)?;
            }
        }
        if !import.wait()?.success() || run("nix-store", &["--check-validity", &r.system]).is_err() {
            return Err("The update couldn’t be unpacked. This build carries on as it was.".into());
        }
        self.progress("Getting ready to start it", 0.9);
        run("nix-env", &["--profile", PROFILE, "--set", &r.system])?;
        run(&format!("{}/bin/switch-to-configuration", r.system), &["boot"])?;
        for f in files.into_iter().chain([list]) {
            let _ = std::fs::remove_file(f);
        }
        kos_bus::log("system.updated", json!({"build": r.build, "from": about()["build"]}));
        Ok(json!({"build": r.build, "restart": true}))
    }

    fn back(&self) -> Result<Value> {
        run("nix-env", &["--profile", PROFILE, "--rollback"])?;
        run(&format!("{PROFILE}/bin/switch-to-configuration"), &["boot"])?;
        kos_bus::log("system.went_back", json!({"from": about()["build"]}));
        Ok(json!({"restart": true}))
    }

    fn drives(&self) -> Result<Vec<Value>> {
        let out = run("lsblk", &install::LSBLK)?;
        Ok(install::drives(&serde_json::from_str(&out)?))
    }

    /// Takes hold of the drive that was chosen, or says why not. While it's
    /// held, Linux can't give its place to another, even if it's pulled out:
    /// so it's held first, then looked at again.
    fn hold(&self, id: &str) -> Result<(Value, std::fs::File)> {
        let drive = install::find(id, &self.drives()?)?.clone();
        let path = text(&drive, "path")?;
        let held = std::fs::File::open(path).map_err(|e| Fault(format!("The drive couldn’t be opened, so nothing was erased: {e}.")))?;
        // Linux gives a drive to one alone only if nothing on it is in use,
        // whether or not it's in a list of folders: a RAID, or part of a pool.
        std::fs::OpenOptions::new().read(true).custom_flags(libc::O_EXCL).open(path).map_err(|_| install::in_use(&drive))?;
        install::find(id, &self.drives()?)?;
        Ok((drive, held))
    }

    fn install(&self, p: &Value) -> Result<Value> {
        let (id, password, name) = (text(p, "drive")?, text(p, "password")?, text(p, "name")?);
        install::check(password, name)?;
        let (drive, _held) = self.hold(id)?; // until it's done
        let disk = text(&drive, "path")?;
        let which = json!({"drive": drive["name"], "serial": drive["serial"], "at": disk});
        kos_bus::log("system.install_started", which.clone());
        let system = std::fs::canonicalize("/run/current-system")?;
        let steps = install::plan(disk, &system.to_string_lossy(), Path::new("/dev/tpmrm0").exists());
        let mut chip = false;
        let copying = steps.iter().position(|s| s.program == "nix").unwrap_or(steps.len());
        let done = steps.iter().enumerate().try_for_each(|(i, s)| {
            // Copying is nearly all of the time, so it's nearly all of the bar:
            // how full the new drive is, against this one.
            let went = std::sync::atomic::AtomicBool::new(false);
            let fed = std::thread::scope(|t| {
                if i == copying {
                    t.spawn(|| {
                        while !went.load(std::sync::atomic::Ordering::Relaxed) {
                            let part = used(install::AT) / used("/").max(1.0);
                            self.progress(s.say, 0.05 + 0.9 * part.min(1.0));
                            std::thread::sleep(std::time::Duration::from_secs(1));
                        }
                    });
                } else {
                    self.progress(s.say, if i < copying { 0.05 * i as f64 / copying as f64 } else { 0.96 });
                }
                let fed = feed(s, password);
                went.store(true, std::sync::atomic::Ordering::Relaxed);
                fed
            });
            match fed {
                Ok(()) => chip |= s.program == "systemd-cryptenroll",
                Err(e) if s.optional => eprintln!("kos-system: carried on without: {e}"),
                Err(e) => return Err(Fault(format!("{} didn’t work: {e} The computer you’re using now is as it was.", s.say))),
            }
            Ok(())
        });
        let done = done.and_then(|_| person(Path::new(install::AT), name, password));
        let _ = run("umount", &["--recursive", install::AT]);
        let _ = run("cryptsetup", &["close", "kalibre-new"]);
        done?;
        kos_bus::log("system.installed", json!({"which": which, "chip": chip}));
        Ok(json!({"chip": chip}))
    }
}

/// Bytes in use on the drive a folder is on.
fn used(at: &str) -> f64 {
    let Ok(at) = std::ffi::CString::new(at) else { return 0.0 };
    let mut v: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(at.as_ptr(), &mut v) } != 0 {
        return 0.0;
    }
    (v.f_blocks - v.f_bfree) as f64 * v.f_frsize as f64
}

fn feed(s: &install::Step, password: &str) -> Result<()> {
    let mut c = Command::new(s.program)
        .args(&s.args)
        .stdin(if s.password { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Fault(format!("{} couldn’t start: {e}.", s.program)))?;
    if let Some(mut i) = c.stdin.take() {
        i.write_all(password.as_bytes())?;
    }
    let out = c.wait_with_output()?;
    if out.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&out.stderr);
    eprintln!("kos-system: {} said:\n{}", s.program, why.trim());
    Err(Fault(format!("{}.", why.trim().lines().last().unwrap_or("no reason given").trim_end_matches('.'))))
}

/// The person's name and password on the new drive, and that it asks for it.
fn person(root: &Path, name: &str, password: &str) -> Result<()> {
    let keep = root.join("var/lib/kalibre");
    std::fs::create_dir_all(&keep)?;
    let mut c = Command::new("mkpasswd").args(["--method=yescrypt", "--stdin"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
    c.stdin.take().ok_or("The password couldn’t be kept.")?.write_all(password.as_bytes())?;
    let out = c.wait_with_output()?;
    if !out.status.success() {
        return Err("The password couldn’t be kept.".into());
    }
    // Read once by kos-person at the first start, which sets them and removes it.
    let first = json!({"name": name, "password": String::from_utf8_lossy(&out.stdout).trim(), "lock": true});
    let f = keep.join("person.json");
    kos_bus::write_whole(&f, first.to_string().as_bytes())?;
    std::fs::set_permissions(&f, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    Ok(())
}

/// Asked at each start, before a new build is trusted: is the desk there, is
/// there sound, do the services answer? If not, the computer starts again,
/// and after three tries the start-up menu goes back to the build before.
fn health() -> Result<()> {
    let uid = std::env::var("KOS_USER_UID").unwrap_or("1000".into());
    let run_dir = PathBuf::from(format!("/run/user/{uid}"));
    let needed = [
        ("the activity log", PathBuf::from("/run/kalibre/log.sock")),
        ("the sound", run_dir.join("pipewire-0")),
        ("the permissions", run_dir.join("kalibre/permit.sock")),
        ("the apps", run_dir.join("kalibre/apps.sock")),
        ("the sound service", run_dir.join("kalibre/audio.sock")),
        ("the desk", run_dir.join("kalibre/desk")),
    ];
    let until = Instant::now() + Duration::from_secs(std::env::var("KOS_HEALTH_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(120));
    loop {
        let missing: Vec<&str> = needed.iter().filter(|(_, p)| !p.exists()).map(|(n, _)| *n).collect();
        if missing.is_empty() {
            println!("KalibreOS started well.");
            return Ok(());
        }
        if Instant::now() > until {
            return Err(Fault(format!("This build didn’t start properly: {} never came.", missing.join(", "))));
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

impl Service for System {
    fn call(&self, peer: &Peer, method: &str, p: &Value) -> Result<Value> {
        let person: u32 = std::env::var("KOS_USER_UID").ok().and_then(|u| u.parse().ok()).unwrap_or(1000);
        if peer.uid != 0 && peer.uid != person {
            return Err("Only the person using this computer can ask for that.".into());
        }
        let job = |say: &str, f: &dyn Fn() -> Result<Value>| {
            self.begin(say)?;
            let r = f();
            self.progress("Done", 1.0);
            r
        };
        match method {
            "about" => {
                let mut a = about();
                a["busy"] = json!(*self.busy.lock().unwrap());
                a["portable"] = json!(!Path::new("/dev/mapper/root").exists());
                a["undone"] = kos_bus::read_json(Path::new(UNDONE)).unwrap_or(json!(null));
                a["chip"] = json!(Path::new("/dev/tpmrm0").exists());
                a["kernel"] = json!(std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default().trim());
                Ok(a)
            }
            "check" => Ok(json!(self.check()?)),
            "update" => job("updating", &|| self.update()),
            "go_back" => job("going back", &|| self.back()),
            "drives" => Ok(json!(self.drives()?)),
            "install" => job("installing", &|| self.install(p)),
            "restart" => run("systemctl", &["reboot"]).map(|_| json!(true)),
            "turn_off" => run("systemctl", &["poweroff"]).map(|_| json!(true)),
            "networks" => reach::networks(),
            "join" => reach::join(text(p, "name")?, p["password"].as_str().unwrap_or("")),
            "leave" => reach::leave(text(p, "name")?),
            "bluetooth" => reach::bluetooth(p["look"] == json!(true)),
            "bluetooth_join" => reach::bluetooth_join(text(p, "address")?, p["on"] != json!(false)),
            "zones" => reach::zones(),
            "set_zone" => reach::set_zone(text(p, "zone")?),
            // The person has read that an update was undone.
            "read" => std::fs::remove_file(UNDONE).or(Ok::<_, Fault>(())).map(|_| json!(true)),
            "sleep" => run("systemctl", &["suspend"]).map(|_| json!(true)),
            _ => Err(Fault(format!("The system has no “{method}”."))),
        }
    }
}

const UNDONE: &str = "/var/lib/kalibre/undone.json";

/// If the newest build was given up on and this older one was started in its
/// place: forget that build, so what's running is what's kept, and leave word
/// for the bar to say so.
fn undone() -> Result<()> {
    let (newest, this) = (std::fs::canonicalize(PROFILE)?, std::fs::canonicalize("/run/booted-system")?);
    if newest == this {
        return Ok(());
    }
    let mut menu = vec![];
    for e in std::fs::read_dir("/boot/loader/entries")?.flatten() {
        menu.push((e.file_name().to_string_lossy().into_owned(), std::fs::read_to_string(e.path())?));
    }
    if !release::given_up(&menu, &newest.to_string_lossy()) {
        return Ok(()); // chosen by hand from the menu
    }
    let of = |p: &Path| p.file_name().and_then(|n| n.to_str()?.strip_prefix("system-")?.strip_suffix("-link")?.parse::<u32>().ok());
    let bad = of(&std::fs::read_link(PROFILE)?).ok_or("The builds aren’t numbered as expected.")?;
    let good = std::fs::read_dir(Path::new(PROFILE).parent().unwrap_or(Path::new("/")))?
        .flatten()
        .filter(|e| std::fs::canonicalize(e.path()).is_ok_and(|t| t == this))
        .filter_map(|e| of(&e.path()))
        .max()
        .ok_or("The build that’s running isn’t among those kept.")?;
    let build = kos_bus::read_json(&newest.join("etc/kalibre/build.json")).map(|b| b["build"].clone()).unwrap_or(json!(0));
    run("nix-env", &["--profile", PROFILE, "--switch-generation", &good.to_string()])?;
    run("nix-env", &["--profile", PROFILE, "--delete-generations", &bad.to_string()])?;
    std::fs::write(UNDONE, json!({"build": build}).to_string())?;
    kos_bus::log("system.update_undone", json!({"build": build, "back_to": about()["build"]}));
    Ok(())
}

fn main() -> Result<()> {
    if std::env::args().nth(1).as_deref() == Some("health") {
        return health();
    }
    // `kos-system prove FOLDER KEY`: is this release one a computer would take?
    if let [_, what, dir, key] = &std::env::args().collect::<Vec<_>>()[..] {
        if what == "prove" {
            let at = |n: &str| Path::new(dir).join(n);
            let r = release::prove(&std::fs::read(at("release.json"))?, &std::fs::read_to_string(at("release.json.sig"))?, key, 0)?;
            for p in r.parts.iter().chain([&r.shared]) {
                if release::fingerprint(&at(&p.name))? != p.sha256 {
                    return Err(Fault(format!("{} isn’t what was signed for.", p.name)));
                }
            }
            println!("Build {} is good: {} parts, all as signed.", r.build, r.parts.len() + 1);
            return Ok(());
        }
    }
    if let Err(e) = undone() {
        eprintln!("kos-system: couldn’t tell whether an update was undone: {e}");
    }
    let hub = Hub::default();
    kos_bus::serve("system", Arc::new(System { busy: Mutex::default(), hub: hub.clone() }), hub, true)
}
