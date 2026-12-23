//! kos-log: what happened on this computer, in a log that can't be quietly
//! changed. Every line carries the fingerprint of the one before it, so a
//! line altered, added or taken out breaks the chain, and `verify` says where.
//! It runs as a user of its own; nothing else can write its file.

use kos_bus::{Fault, Hub, Peer, Result, Service};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

const START: &str = "KalibreOS";
/// Kept in memory for the Activity page; the file holds everything.
const RECENT: usize = 5000;

fn fingerprint(prev: &str, body: &Value) -> String {
    let mut h = Sha256::new();
    h.update(prev);
    h.update(body.to_string()); // serde_json writes keys in order: always the same text
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

struct Log {
    path: PathBuf,
    state: Mutex<State>,
    hub: Hub,
}
struct State {
    file: File,
    n: u64,
    last: String,
    recent: VecDeque<Value>,
}

impl Log {
    fn open(path: PathBuf, hub: Hub) -> Result<Log> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        let mut s = State { file, n: 0, last: START.into(), recent: VecDeque::new() };
        let mut whole = true;
        for line in BufReader::new(File::open(&path)?).lines().map_while(|l| l.ok()) {
            let Ok(v) = serde_json::from_str::<Value>(&line) else {
                whole = false;
                continue;
            };
            whole = true;
            s.n = v["n"].as_u64().unwrap_or(s.n + 1);
            s.last = v["hash"].as_str().unwrap_or("").into();
            keep(&mut s.recent, v);
        }
        if !whole {
            s.file.write_all(b"\n")?; // the power went in the middle of a line: start a new one
        }
        Ok(Log { path, state: Mutex::new(s), hub })
    }

    fn append(&self, peer: &Peer, what: &str, detail: &Value) -> Result<Value> {
        let mut s = self.state.lock().unwrap();
        let body = json!({
            "n": s.n + 1,
            "at": SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0),
            "program": peer.program(), "uid": peer.uid, "pid": peer.pid,
            "what": what, "detail": detail,
        });
        let hash = fingerprint(&s.last, &body);
        let mut full = body;
        full["hash"] = json!(hash);
        s.file.write_all(format!("{full}\n").as_bytes())?;
        s.n += 1;
        s.last = hash;
        keep(&mut s.recent, full.clone());
        drop(s);
        self.hub.tell("appended", full);
        Ok(json!(true))
    }

    fn list(&self, p: &Value) -> Value {
        let s = self.state.lock().unwrap();
        let before = p["before"].as_u64().unwrap_or(u64::MAX);
        let limit = p["limit"].as_u64().unwrap_or(200).min(1000) as usize;
        let search = p["search"].as_str().unwrap_or("").to_lowercase();
        let found: Vec<&Value> = s
            .recent
            .iter()
            .rev()
            .filter(|v| v["n"].as_u64().unwrap_or(0) < before)
            .filter(|v| search.is_empty() || v.to_string().to_lowercase().contains(&search))
            .take(limit)
            .collect();
        json!(found)
    }

    fn verify(&self) -> Result<Value> {
        let _hold = self.state.lock().unwrap();
        let mut last = START.to_string();
        let mut count = 0u64;
        for line in BufReader::new(File::open(&self.path)?).lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let mut v: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
            let said = v["hash"].as_str().unwrap_or("").to_string();
            if let Some(o) = v.as_object_mut() {
                o.remove("hash");
            }
            count += 1;
            if fingerprint(&last, &v) != said {
                return Ok(json!({"whole": false, "broken_at": count}));
            }
            last = said;
        }
        Ok(json!({"whole": true, "lines": count}))
    }
}

fn keep(recent: &mut VecDeque<Value>, v: Value) {
    if recent.len() == RECENT {
        recent.pop_front();
    }
    recent.push_back(v);
}

impl Service for Log {
    fn call(&self, peer: &Peer, method: &str, p: &Value) -> Result<Value> {
        match method {
            "append" => self.append(peer, kos_bus::text(p, "what")?, &p["detail"]),
            "list" => Ok(self.list(p)),
            "verify" => self.verify(),
            _ => Err(Fault(format!("The log has no “{method}”."))),
        }
    }
}

fn main() -> Result<()> {
    let path = std::env::var_os("KOS_LOG").map(PathBuf::from).unwrap_or("/var/log/kalibre/activity.jsonl".into());
    let hub = Hub::default();
    let log = Log::open(path, hub.clone())?;
    log.append(&Peer::me(), "log.started", &Value::Null)?;
    kos_bus::serve("log", Arc::new(log), hub, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_line_is_found() {
        let path = std::env::temp_dir().join(format!("kos-log-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let log = Log::open(path.clone(), Hub::default()).unwrap();
        for i in 0..5 {
            log.append(&Peer::me(), "app.opened", &json!({"app": format!("app{i}")})).unwrap();
        }
        assert_eq!(log.verify().unwrap(), json!({"whole": true, "lines": 5}));
        assert_eq!(log.list(&json!({"limit": 2})).as_array().unwrap().len(), 2);
        assert_eq!(log.list(&json!({"search": "APP3"})).as_array().unwrap().len(), 1);

        // Opened again, it carries on the same chain.
        drop(log);
        let log = Log::open(path.clone(), Hub::default()).unwrap();
        log.append(&Peer::me(), "app.closed", &json!({})).unwrap();
        assert_eq!(log.verify().unwrap()["lines"], 6);

        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, text.replace("app2", "appX")).unwrap();
        assert_eq!(log.verify().unwrap(), json!({"whole": false, "broken_at": 3}));
        let cut: Vec<&str> = text.lines().enumerate().filter(|(i, _)| *i != 3).map(|(_, l)| l).collect();
        std::fs::write(&path, cut.join("\n") + "\n").unwrap();
        assert_eq!(log.verify().unwrap()["broken_at"], 4);
        let _ = std::fs::remove_file(path);
    }
}
