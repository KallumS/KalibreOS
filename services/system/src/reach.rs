//! Networks, Bluetooth and the time zone: what a stick meets anew at every
//! computer. NetworkManager and BlueZ do the work; this asks them.

use kos_bus::{run, Fault, Result};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// nmcli's terse lines: fields split by “:”, with “\:” for a colon in a name.
fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut c = line.chars();
    while let Some(ch) = c.next() {
        match ch {
            '\\' => out.last_mut().unwrap().extend(c.next()),
            ':' => out.push(String::new()),
            _ => out.last_mut().unwrap().push(ch),
        }
    }
    out
}

fn wireless(out: &str) -> Vec<Value> {
    // One row a name: a network with five aerials is one network, at its strongest.
    let mut best: BTreeMap<String, (u64, bool, bool)> = BTreeMap::new();
    for f in out.lines().map(fields).filter(|f| f.len() >= 4 && !f[1].is_empty()) {
        let strength = f[2].parse().unwrap_or(0);
        let e = best.entry(f[1].clone()).or_insert((0, false, false));
        *e = (e.0.max(strength), e.1 | (f[0] == "*"), !f[3].is_empty() && f[3] != "--");
    }
    let mut all: Vec<_> = best.into_iter().collect();
    all.sort_by_key(|(_, (s, on, _))| (!on, u64::MAX - s));
    all.into_iter().map(|(name, (strength, on, locked))| json!({"name": name, "strength": strength, "on": on, "locked": locked})).collect()
}

pub fn networks() -> Result<Value> {
    let devices = run("nmcli", &["-t", "-f", "TYPE,STATE,CONNECTION", "device"])?;
    let has = |t: &str| devices.lines().map(fields).any(|f| f[0] == t);
    let wired = devices.lines().map(fields).any(|f| f[0] == "ethernet" && f.get(1).is_some_and(|s| s == "connected"));
    let found = if has("wifi") { wireless(&run("nmcli", &["-t", "-f", "IN-USE,SSID,SIGNAL,SECURITY", "device", "wifi", "list"])?) } else { vec![] };
    Ok(json!({"wired": wired, "wifi": has("wifi"), "found": found}))
}

fn plain<'a>(s: &'a str, what: &str) -> Result<&'a str> {
    // Never read as an option.
    if s.is_empty() || s.starts_with('-') || s.chars().any(char::is_control) {
        return Err(Fault(format!("That isn’t a {what}.")));
    }
    Ok(s)
}

pub fn join(name: &str, password: &str) -> Result<Value> {
    let name = plain(name, "network’s name")?;
    if password.is_empty() {
        // One already known, or open.
        if run("nmcli", &["connection", "up", "id", name]).is_ok() {
            return Ok(json!(true));
        }
        return run("nmcli", &["device", "wifi", "connect", name]).map(|_| json!(true)).map_err(|_| Fault(format!("“{name}” wouldn’t connect. If it has a password, type it and try again.")));
    }
    let _ = run("nmcli", &["connection", "delete", "id", name]);
    run("nmcli", &["device", "wifi", "connect", name, "password", password]).map(|_| json!(true)).map_err(|_| {
        let _ = run("nmcli", &["connection", "delete", "id", name]);
        Fault(format!("“{name}” wouldn’t connect. Check the password, then try again."))
    })
}

pub fn leave(name: &str) -> Result<Value> {
    run("nmcli", &["connection", "delete", "id", plain(name, "network’s name")?]).map(|_| json!(true))
}

fn listed(out: &str) -> Vec<(String, String)> {
    out.lines().filter_map(|l| l.strip_prefix("Device ")?.split_once(' ')).map(|(a, n)| (a.to_string(), n.to_string())).collect()
}

pub fn bluetooth(look: bool) -> Result<Value> {
    if !std::fs::read_dir("/sys/class/bluetooth").is_ok_and(|mut d| d.next().is_some()) {
        return Ok(json!({"there": false, "found": []}));
    }
    if look {
        let _ = run("bluetoothctl", &["power", "on"]);
        let _ = run("bluetoothctl", &["--timeout", "8", "scan", "on"]);
    }
    let (all, paired, on) = (listed(&run("bluetoothctl", &["devices"])?), listed(&run("bluetoothctl", &["devices", "Paired"])?), listed(&run("bluetoothctl", &["devices", "Connected"])?));
    let within = |set: &[(String, String)], a: &str| set.iter().any(|(b, _)| a == b);
    // One that gives no name shows its address with dashes: nothing anyone would choose.
    let mut found: Vec<Value> = all.iter().filter(|(a, n)| *n != a.replace(':', "-")).map(|(a, n)| json!({"address": a, "name": n, "paired": within(&paired, a), "on": within(&on, a)})).collect();
    found.sort_by_key(|d| (d["on"] != json!(true), d["paired"] != json!(true)));
    Ok(json!({"there": true, "found": found}))
}

pub fn bluetooth_join(address: &str, on: bool) -> Result<Value> {
    if address.len() != 17 || !address.chars().all(|c| c.is_ascii_hexdigit() || c == ':') {
        return Err(Fault("That isn’t a Bluetooth device.".into()));
    }
    if !on {
        return run("bluetoothctl", &["disconnect", address]).map(|_| json!(true));
    }
    let _ = run("bluetoothctl", &["--timeout", "20", "pair", address]);
    let _ = run("bluetoothctl", &["trust", address]);
    run("bluetoothctl", &["--timeout", "10", "connect", address]).map(|_| json!(true)).map_err(|_| Fault("It wouldn’t connect. Put it in pairing mode, near this computer, then try again.".into()))
}

pub fn zones() -> Result<Value> {
    let now = run("timedatectl", &["show", "--property=Timezone", "--value"])?;
    let all = run("timedatectl", &["list-timezones"])?;
    Ok(json!({"now": now.trim(), "all": all.lines().collect::<Vec<_>>()}))
}

pub fn set_zone(zone: &str) -> Result<Value> {
    run("timedatectl", &["set-timezone", plain(zone, "time zone")?]).map(|_| json!(true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_row_a_network_joined_first_then_strongest() {
        let v = wireless(" :Café\\: Quay:40:WPA2\n :Studio:55:WPA2 WPA3\n :Studio:81:WPA2 WPA3\n*:Phone:30:WPA2\n ::90:WPA2\n :Open:20:\n");
        let names: Vec<_> = v.iter().map(|n| n["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["Phone", "Studio", "Café: Quay", "Open"]);
        assert_eq!(v[1]["strength"], 81);
        assert_eq!(v[3]["locked"], false);
    }

    #[test]
    fn a_name_is_never_an_option() {
        assert!(join("--help", "x").is_err());
        assert!(bluetooth_join("; reboot", true).is_err());
        assert!(set_zone("").is_err());
    }
}
