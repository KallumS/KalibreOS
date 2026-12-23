//! kos-permit: what each app may do, and the one place that asks.
//!
//! Nothing is allowed until the person says so. An app that wants something
//! waits here while the menu bar shows the question; "Allow" and "Don't
//! Allow" are remembered, "Allow Once" isn't. No answer in two minutes is a no.

use kos_bus::{text, Fault, Hub, Peer, Result, Service};
use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// What can be asked for. Anything else is refused outright.
const KINDS: [&str; 5] = ["microphone", "camera", "network", "files", "control"];

struct Question {
    id: u64,
    about: Value,
    answer: Option<String>,
}
#[derive(Default)]
struct State {
    grants: Map<String, Value>,
    asking: Vec<Question>,
    next: u64,
}
struct Permit {
    path: PathBuf,
    state: Mutex<State>,
    answered: Condvar,
    hub: Hub,
    patience: Duration,
}

/// "files:Music" is about files; "microphone" about the microphone.
fn known(permission: &str) -> Result<()> {
    let kind = permission.split(':').next().unwrap_or("");
    if KINDS.contains(&kind) {
        Ok(())
    } else {
        Err(Fault(format!("There’s no permission called “{permission}”.")))
    }
}

impl Permit {
    fn open(path: PathBuf, hub: Hub, patience: Duration) -> Permit {
        let grants = kos_bus::read_json(&path).and_then(|v| v.as_object().cloned()).unwrap_or_default();
        Permit { path, state: Mutex::new(State { grants, ..Default::default() }), answered: Condvar::new(), hub, patience }
    }

    fn save(&self, s: &State) -> Result<()> {
        kos_bus::write_whole(&self.path, serde_json::to_string_pretty(&s.grants)?.as_bytes())
    }

    fn set(&self, app: &str, permission: &str, answer: &str) -> Result<Value> {
        known(permission)?;
        let mut s = self.state.lock().unwrap();
        let entry = s.grants.entry(app).or_insert_with(|| json!({}));
        match answer {
            "allow" | "deny" => entry[permission] = json!(answer),
            "ask" => {
                if let Some(o) = entry.as_object_mut() {
                    o.remove(permission);
                }
            }
            _ => return Err("An answer is “allow”, “deny” or “ask”.".into()),
        }
        self.save(&s)?;
        drop(s);
        kos_bus::log("permission.set", json!({"app": app, "permission": permission, "answer": answer}));
        self.hub.tell("changed", json!({"app": app, "permission": permission, "answer": answer}));
        Ok(json!(true))
    }

    fn ask(&self, p: &Value) -> Result<Value> {
        let (app, permission) = (text(p, "app")?, text(p, "permission")?);
        known(permission)?;
        let mut s = self.state.lock().unwrap();
        if let Some(a) = s.grants.get(app).and_then(|g| g[permission].as_str()) {
            return Ok(json!({"answer": a, "asked": false}));
        }
        s.next += 1;
        let id = s.next;
        let about = json!({"id": id, "app": app, "name": p["name"], "permission": permission,
                           "reason": p["reason"], "detail": p["detail"], "words": p["words"], "once_only": p["once_only"]});
        s.asking.push(Question { id, about: about.clone(), answer: None });
        self.hub.tell("asking", about);
        let (mut s, _) = self
            .answered
            .wait_timeout_while(s, self.patience, |s| s.asking.iter().any(|q| q.id == id && q.answer.is_none()))
            .unwrap();
        let at = s.asking.iter().position(|q| q.id == id).ok_or("The question went away.")?;
        let said = s.asking.remove(at).answer;
        drop(s);
        self.hub.tell("answered", json!({"id": id}));
        let said = said.unwrap_or_else(|| "nothing".into());
        kos_bus::log("permission.asked", json!({"app": app, "permission": permission, "answer": said, "detail": p["detail"]}));
        // A question that can only be about this one time is never remembered as a yes.
        let once = p["once_only"] == json!(true);
        if (said == "allow" && !once) || said == "deny" && !once {
            self.set(app, permission, &said)?;
        }
        Ok(json!({"answer": if said.starts_with("allow") { "allow" } else { "deny" }, "asked": true}))
    }

    fn answer(&self, p: &Value) -> Result<Value> {
        let id = p["id"].as_u64().ok_or("“id” is missing.")?;
        let answer = text(p, "answer")?;
        if !["allow", "allow_once", "deny"].contains(&answer) {
            return Err("An answer is “allow”, “allow_once” or “deny”.".into());
        }
        let mut s = self.state.lock().unwrap();
        let q = s.asking.iter_mut().find(|q| q.id == id).ok_or("That question has already been answered.")?;
        q.answer = Some(answer.into());
        self.answered.notify_all();
        Ok(json!(true))
    }
}

impl Service for Permit {
    fn call(&self, _: &Peer, method: &str, p: &Value) -> Result<Value> {
        match method {
            "list" => Ok(json!(self.state.lock().unwrap().grants)),
            "of" => Ok(self.state.lock().unwrap().grants.get(text(p, "app")?).cloned().unwrap_or_else(|| json!({}))),
            "set" => self.set(text(p, "app")?, text(p, "permission")?, text(p, "answer")?),
            "forget" => {
                let mut s = self.state.lock().unwrap();
                s.grants.remove(text(p, "app")?);
                self.save(&s)?;
                Ok(json!(true))
            }
            "ask" => self.ask(p),
            "pending" => Ok(json!(self.state.lock().unwrap().asking.iter().map(|q| &q.about).collect::<Vec<_>>())),
            "answer" => self.answer(p),
            _ => Err(Fault(format!("Permissions has no “{method}”."))),
        }
    }
}

fn main() -> Result<()> {
    let hub = Hub::default();
    let permit = Permit::open(kos_bus::data_dir().join("permissions.json"), hub.clone(), Duration::from_secs(120));
    kos_bus::serve("permit", Arc::new(permit), hub, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn permit(name: &str, ms: u64) -> Arc<Permit> {
        let path = std::env::temp_dir().join(format!("kos-permit-{name}-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        Arc::new(Permit::open(path, Hub::default(), Duration::from_millis(ms)))
    }
    fn asks(p: &Arc<Permit>, q: Value, says: &str) -> Value {
        let (a, says) = (p.clone(), says.to_string());
        let t = std::thread::spawn(move || a.ask(&q).unwrap());
        while p.state.lock().unwrap().asking.is_empty() {
            std::thread::sleep(Duration::from_millis(2));
        }
        let id = p.state.lock().unwrap().asking[0].id;
        p.answer(&json!({"id": id, "answer": says})).unwrap();
        t.join().unwrap()
    }

    #[test]
    fn asked_once_then_remembered() {
        let p = permit("remember", 5000);
        let q = json!({"app": "a", "permission": "microphone"});
        assert_eq!(asks(&p, q.clone(), "allow"), json!({"answer": "allow", "asked": true}));
        assert_eq!(p.ask(&q).unwrap(), json!({"answer": "allow", "asked": false}));
        // Kept on disk.
        let again = Permit::open(p.path.clone(), Hub::default(), Duration::from_millis(1));
        assert_eq!(again.ask(&q).unwrap()["answer"], "allow");
        // Another app isn't let in by it.
        assert_eq!(again.ask(&json!({"app": "b", "permission": "microphone"})).unwrap()["answer"], "deny");
    }

    #[test]
    fn once_is_once() {
        let p = permit("once", 5000);
        let q = json!({"app": "a", "permission": "camera"});
        assert_eq!(asks(&p, q.clone(), "allow_once")["answer"], "allow");
        assert_eq!(asks(&p, q, "deny")["answer"], "deny");
        let q = json!({"app": "ai", "permission": "control:change", "once_only": true});
        assert_eq!(asks(&p, q.clone(), "allow")["answer"], "allow");
        assert_eq!(asks(&p, q, "deny")["answer"], "deny");
    }

    #[test]
    fn no_answer_is_a_no_and_is_not_remembered() {
        let p = permit("silence", 20);
        let q = json!({"app": "a", "permission": "network"});
        assert_eq!(p.ask(&q).unwrap(), json!({"answer": "deny", "asked": true}));
        assert!(p.state.lock().unwrap().grants.is_empty());
        assert!(p.ask(&json!({"app": "a", "permission": "everything"})).is_err());
    }
}
