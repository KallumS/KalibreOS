//! kos-mcp: lets an AI work this computer, when the person says so.
//!
//! It speaks the Model Context Protocol, as Kalibre does: over HTTP to this
//! computer alone (http://127.0.0.1:47200/mcp, with a key), or `kos-mcp
//! --stdio` for a program that starts it. It's off until switched on in the
//! menu bar. Everything that changes something is asked about, unless the
//! person has said not to; everything is logged as the AI's; and Stop stops it.

mod pointer;
mod tools;

use base64::Engine;
use kos_bus::{call, text, Fault, Hub, Peer, Result, Service};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tools::{Gave, Needs, TOOLS};

const PORT: u16 = 47200;

/// Another port only while being tested (tools/test-ai.py).
fn port() -> u16 {
    std::env::var("KOS_AI_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(PORT)
}
const VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

struct State {
    on: bool,
    /// Ask before each change (true until the person says otherwise).
    ask: bool,
    key: String,
    agent: String,
    doing: Option<String>,
    used: u64,
}

struct Mcp {
    path: PathBuf,
    state: Mutex<State>,
    hub: Hub,
}

fn new_key() -> Result<String> {
    let mut b = [0u8; 24];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut b)?;
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b))
}

impl Mcp {
    fn open(path: PathBuf, hub: Hub) -> Result<Mcp> {
        let v = kos_bus::read_json(&path).unwrap_or(json!({}));
        let key = match v["key"].as_str() {
            Some(k) if k.len() >= 32 => k.into(),
            _ => new_key()?,
        };
        let state = State { on: v["on"] == json!(true), ask: v["ask"] != json!(false), key, agent: String::new(), doing: None, used: 0 };
        let m = Mcp { path, state: Mutex::new(state), hub };
        m.save()?;
        Ok(m)
    }

    fn save(&self) -> Result<()> {
        let s = self.state.lock().unwrap();
        kos_bus::write_whole(&self.path, json!({"on": s.on, "ask": s.ask, "key": s.key}).to_string().as_bytes())?;
        std::fs::set_permissions(&self.path, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
        Ok(())
    }

    fn view(&self) -> Value {
        let s = self.state.lock().unwrap();
        json!({"on": s.on, "ask": s.ask, "agent": s.agent, "doing": s.doing, "used": s.used,
               "address": format!("http://127.0.0.1:{}/mcp", port()), "key": s.key})
    }

    fn tell(&self) {
        let mut v = self.view();
        v.as_object_mut().map(|o| o.remove("key"));
        self.hub.tell("changed", v);
    }

    /// One message in; its answer, or None for a notification.
    fn message(&self, m: &Value) -> Option<Value> {
        let id = m.get("id").filter(|i| !i.is_null())?.clone();
        let wrong = |code: i32, say: &str| json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": say}});
        if !self.state.lock().unwrap().on {
            return Some(wrong(-32000, "AI control is off. The person can switch it on in KalibreOS’s menu bar."));
        }
        let p = &m["params"];
        let result = match m["method"].as_str().unwrap_or("") {
            "initialize" => {
                let name = p["clientInfo"]["name"].as_str().unwrap_or("An AI").chars().filter(|c| !c.is_control()).take(40).collect::<String>();
                self.state.lock().unwrap().agent = name.clone();
                kos_bus::log("ai.connected", json!({"agent": name}));
                self.tell();
                let asked = p["protocolVersion"].as_str().unwrap_or("");
                let version = VERSIONS.iter().find(|v| **v == asked).unwrap_or(&VERSIONS[0]);
                json!({"protocolVersion": version, "capabilities": {"tools": {}}, "serverInfo": {"name": "KalibreOS", "version": env!("CARGO_PKG_VERSION")},
                       "instructions": "KalibreOS is an operating system for making sound. Call get_system first. Paths are from Home. The person is asked before anything is changed, so a tool may take a while, or be refused: don't ask again for the same thing."})
            }
            "ping" => json!({}),
            "tools/list" => json!({"tools": tools::describe()}),
            "tools/call" => self.tool(p["name"].as_str().unwrap_or(""), &p["arguments"]),
            _ => return Some(wrong(-32601, "KalibreOS doesn’t have that.")),
        };
        Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
    }

    fn tool(&self, name: &str, args: &Value) -> Value {
        let done = self.allowed(name, args).and_then(|_| {
            let doing = |d: Option<String>| {
                self.state.lock().unwrap().doing = d;
                self.tell();
            };
            doing(Some(name.replace('_', " ")));
            let r = tools::use_tool(name, args, &kos_bus::home());
            self.state.lock().unwrap().used += 1;
            doing(None);
            r
        });
        let agent = self.state.lock().unwrap().agent.clone();
        // What was typed or written isn't copied into the log, only that it was.
        let mut said = args.clone();
        if let Some(o) = said.as_object_mut() {
            if let Some(t) = o.get_mut("text") {
                *t = json!(format!("({} letters)", t.as_str().map_or(0, |t| t.chars().count())));
            }
        }
        let wrong = done.as_ref().err().map(|e| e.0.clone());
        kos_bus::log("ai.used", json!({"agent": agent, "tool": name, "with": said, "wrong": wrong}));
        match done {
            Ok(Gave::Data(Value::String(s))) => json!({"content": [{"type": "text", "text": s}]}),
            Ok(Gave::Data(v)) => json!({"content": [{"type": "text", "text": v.to_string()}]}),
            Ok(Gave::Picture(p)) => json!({"content": [{"type": "image", "mimeType": "image/jpeg", "data": base64::engine::general_purpose::STANDARD.encode(p)}]}),
            Err(e) => json!({"content": [{"type": "text", "text": e.0}], "isError": true}),
        }
    }

    fn allowed(&self, name: &str, args: &Value) -> Result<()> {
        let tool = TOOLS.iter().find(|t| t.name == name).ok_or_else(|| Fault(format!("There’s no tool called “{name}”.")))?;
        if tool.needs == Needs::Nothing {
            return Ok(());
        }
        // An AI can't answer the question about itself: nothing it does to the
        // screen works while any question is waiting.
        let waiting = call("permit", "pending", json!({}))?;
        if ["click", "type_text", "press_keys"].contains(&name) && waiting.as_array().is_none_or(|w| !w.is_empty()) {
            return Err("The person is being asked something. Wait until they’ve answered.".into());
        }
        let (ask, agent) = {
            let s = self.state.lock().unwrap();
            (s.ask, if s.agent.is_empty() { "An AI".to_string() } else { s.agent.clone() })
        };
        if !ask {
            return Ok(());
        }
        let detail = ["path", "from", "to", "id", "keys", "size", "x", "y"]
            .iter()
            .filter_map(|k| args.get(*k).map(|v| v.as_str().map(String::from).unwrap_or_else(|| v.to_string())))
            .collect::<Vec<_>>()
            .join(", ");
        let q = json!({"app": "ai", "name": agent, "permission": format!("control:{name}"), "reason": tool.asks,
                       "detail": detail.chars().take(300).collect::<String>(),
                       // Shown, but never written down: it could be a password.
                       "words": args["text"].as_str().map(|t| t.chars().take(300).collect::<String>()), "once_only": true});
        if call("permit", "ask", q)?["answer"] != json!("allow") {
            return Err("The person said no.".into());
        }
        // Stopped while it was being asked: stopped.
        if !self.state.lock().unwrap().on {
            return Err("AI control was switched off.".into());
        }
        Ok(())
    }
}

impl Service for Mcp {
    fn call(&self, _: &Peer, method: &str, p: &Value) -> Result<Value> {
        match method {
            "state" => return Ok(self.view()),
            "set" => {
                let mut s = self.state.lock().unwrap();
                if let Some(on) = p["on"].as_bool() {
                    s.on = on;
                    if !on {
                        s.agent.clear();
                        s.doing = None;
                    }
                }
                if let Some(ask) = p["ask"].as_bool() {
                    s.ask = ask;
                }
                if p["new_key"] == json!(true) {
                    s.key = new_key()?;
                }
                drop(s);
                self.save()?;
                let mut said = p.clone();
                said.as_object_mut().map(|o| o.remove("key"));
                kos_bus::log("ai.set", said);
                self.tell();
            }
            // `kos-mcp --stdio` passes each message on through here.
            "message" => return Ok(self.message(&serde_json::from_str(text(p, "message")?)?).unwrap_or(Value::Null)),
            _ => return Err(Fault(format!("AI control has no “{method}”."))),
        }
        Ok(json!(true))
    }
}

struct Request {
    method: String,
    path: String,
    origin: String,
    key: String,
    body: Vec<u8>,
}

fn request(s: &TcpStream) -> Option<Request> {
    let mut r = BufReader::new(s.take(4 * 1024 * 1024));
    let mut l = String::new();
    r.read_line(&mut l).ok()?;
    let mut w = l.split_whitespace();
    let mut q = Request { method: w.next()?.into(), path: w.next()?.into(), origin: String::new(), key: String::new(), body: vec![] };
    let mut long = 0usize;
    loop {
        l.clear();
        r.read_line(&mut l).ok()?;
        let Some((k, v)) = l.trim_end().split_once(':') else { break };
        match k.to_lowercase().as_str() {
            "content-length" => long = v.trim().parse().ok()?,
            "origin" => q.origin = v.trim().into(),
            "authorization" => q.key = v.trim().strip_prefix("Bearer ").unwrap_or("").into(),
            _ => {}
        }
    }
    if long > 4 * 1024 * 1024 {
        return None;
    }
    q.body = vec![0; long];
    r.read_exact(&mut q.body).ok()?;
    Some(q)
}

/// As long to say no to a nearly right key as to a wrong one.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |x, (a, b)| x | (a ^ b)) == 0
}

fn answer(m: &Mcp, q: &Request) -> (u16, Option<Value>) {
    // A web page open in a browser can reach this computer too: not this.
    let local = q.origin.is_empty() || ["http://127.0.0.1", "http://localhost"].iter().any(|o| q.origin == *o || q.origin.starts_with(&format!("{o}:")));
    if !local {
        return (403, None);
    }
    if q.path != "/mcp" {
        return (404, None);
    }
    if q.method != "POST" {
        return (405, None);
    }
    if !same(&q.key, &m.state.lock().unwrap().key) {
        return (401, None);
    }
    match serde_json::from_slice::<Value>(&q.body) {
        Ok(v) => m.message(&v).map_or((202, None), |a| (200, Some(a))),
        Err(_) => (400, None),
    }
}

fn http(m: Arc<Mcp>) {
    let Ok(l) = TcpListener::bind(("127.0.0.1", port())) else {
        eprintln!("kos-mcp: port {} is taken; only --stdio will work", port());
        return;
    };
    for s in l.incoming().flatten() {
        let m = m.clone();
        std::thread::spawn(move || {
            let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
            let Some(q) = request(&s) else { return };
            let (code, body) = answer(&m, &q);
            let body = body.map(|b| b.to_string()).unwrap_or_default();
            let _ = write!(&s, "HTTP/1.1 {code} -\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        });
    }
}

fn stdio() -> Result<()> {
    for l in std::io::stdin().lines() {
        let l = l?;
        if l.trim().is_empty() {
            continue;
        }
        let a = call("mcp", "message", json!({"message": l})).unwrap_or_else(|e| {
            let id = serde_json::from_str::<Value>(&l).map(|v| v["id"].clone()).unwrap_or(Value::Null);
            json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32000, "message": e.0}})
        });
        if !a.is_null() {
            println!("{a}");
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--stdio") {
        return stdio();
    }
    // For tools/test-desk.py: --click X Y BUTTON
    if let [_, "--click", x, y, button] = std::env::args().collect::<Vec<_>>().iter().map(|s| s.as_str()).collect::<Vec<_>>()[..] {
        let at = |n: &str| n.parse().map_err(|_| kos_bus::Fault(format!("“{n}” isn’t a number.")));
        return pointer::click(at(x)?, at(y)?, button, 1);
    }
    let hub = Hub::default();
    let m = Arc::new(Mcp::open(kos_bus::data_dir().join("ai.json"), hub.clone())?);
    let h = m.clone();
    std::thread::spawn(move || http(h));
    kos_bus::serve("mcp", m, hub, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_gets_in() {
        let path = std::env::temp_dir().join(format!("kos-ai-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let m = Mcp::open(path.clone(), Hub::default()).unwrap();
        let key = m.state.lock().unwrap().key.clone();
        let q = |origin: &str, key: &str| Request { method: "POST".into(), path: "/mcp".into(), origin: origin.into(), key: key.into(), body: br#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#.to_vec() };
        assert_eq!(answer(&m, &q("https://evil.example", &key)).0, 403);
        assert_eq!(answer(&m, &q("http://localhost.evil.example", &key)).0, 403);
        assert_eq!(answer(&m, &q("", "guess")).0, 401);
        // Off until switched on.
        let (code, a) = answer(&m, &q("", &key));
        assert!(code == 200 && a.unwrap()["error"]["message"].as_str().unwrap().contains("off"));
        m.state.lock().unwrap().on = true;
        let a = answer(&m, &q("http://localhost:3000", &key)).1.unwrap();
        assert_eq!(a["result"]["tools"].as_array().unwrap().len(), TOOLS.len());
        // It can't be let in by a service that isn't there to ask.
        assert!(m.allowed("click", &json!({})).is_err());
        assert!(m.allowed("get_sound", &json!({})).is_ok());
        assert_eq!(m.message(&json!({"method": "notifications/initialized"})), None);
        let _ = std::fs::remove_file(path);
    }
}
