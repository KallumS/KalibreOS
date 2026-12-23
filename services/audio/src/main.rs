//! kos-audio: looks after the system's sound.
//!
//! The sound itself is PipeWire's: one graph, one clock, every app a node in
//! it, so what goes from app to app arrives on the very sample. This service
//! never touches a sample. It keeps the graph the way the musician set it:
//! the buffer, the sample rate, which device, and which port goes to which,
//! put back when a device or app comes back. If it stops, the sound carries on.

mod buffer;
mod graph;

use buffer::Buffer;
use graph::Graph;
use kos_bus::{run, text, Fault, Hub, Peer, Result, Service};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Settings {
    path: PathBuf,
    auto: bool,
    size: u32,
    rate: u32, // 0: whatever is played
    routes: Vec<(String, String)>,
}

impl Settings {
    fn open(path: PathBuf) -> Settings {
        let v = kos_bus::read_json(&path).unwrap_or(Value::Null);
        let routes = v["routes"].as_array().into_iter().flatten();
        Settings {
            path,
            auto: v["auto"].as_bool().unwrap_or(true),
            size: v["buffer"].as_u64().map(|b| b as u32).filter(|b| buffer::SIZES.contains(b)).unwrap_or(buffer::FIRST),
            rate: v["rate"].as_u64().unwrap_or(48000) as u32,
            routes: routes.filter_map(|r| Some((r[0].as_str()?.into(), r[1].as_str()?.into()))).collect(),
        }
    }
    fn save(&self) -> Result<()> {
        let v = json!({"auto": self.auto, "buffer": self.size, "rate": self.rate, "routes": self.routes});
        kos_bus::write_whole(&self.path, serde_json::to_string_pretty(&v)?.as_bytes())
    }
}

struct State {
    graph: Graph,
    settings: Settings,
    buffer: Buffer,
    late: u64,          // blocks that weren't ready in time, since the start
    load: f64,          // the busiest device's block, as a part of the time there is
}

struct Audio {
    state: Mutex<State>,
    hub: Hub,
}

fn setting(key: &str, value: u32) -> Result<()> {
    run("pw-metadata", &["-n", "settings", "0", key, &value.to_string()]).map(|_| ())
}

impl Audio {
    /// Everything the Sound panel shows.
    fn view(&self) -> Value {
        let s = self.state.lock().unwrap();
        let (size, rate) = (s.buffer.size(), if s.settings.rate == 0 { 48000 } else { s.settings.rate });
        let mut v = s.graph.view();
        v["buffer"] = json!(size);
        v["auto"] = json!(s.settings.auto);
        v["sizes"] = json!(buffer::SIZES);
        v["rate"] = json!(s.settings.rate);
        v["buffer_ms"] = json!((f64::from(size) * 1000.0 / f64::from(rate) * 100.0).round() / 100.0);
        v["late"] = json!(s.late);
        v["load"] = json!(s.load);
        v["routes"] = json!(s.settings.routes);
        v
    }

    fn set_up(&self) {
        let (size, rate) = {
            let s = self.state.lock().unwrap();
            (s.buffer.size(), s.settings.rate)
        };
        // One size for everyone, as an ASIO device has: no app can make another wait longer.
        if let Err(e) = setting("clock.force-quantum", size).and_then(|_| setting("clock.force-rate", rate)) {
            eprintln!("kos-audio: the buffer wasn’t set: {e}");
        }
    }

    fn changed(&self) {
        self.hub.tell("changed", self.view());
    }

    /// Saved connections whose two ends are here but not joined.
    fn mend_routes(&self) {
        let missing: Vec<(String, String)> = {
            let s = self.state.lock().unwrap();
            s.settings.routes.iter().filter(|(a, b)| s.graph.can_join(a, b)).cloned().collect()
        };
        for (from, to) in missing {
            let _ = run("pw-link", &[&from, &to]);
        }
    }

    fn connect(&self, from: &str, to: &str, join: bool) -> Result<Value> {
        {
            let s = self.state.lock().unwrap();
            if join {
                s.graph.check(from, to)?;
            }
        }
        if join {
            match run("pw-link", &[from, to]) {
                Err(e) if !e.0.contains("File exists") => return Err(e),
                _ => {}
            }
        } else if let Err(e) = run("pw-link", &["-d", from, to]) {
            if !e.0.contains("No such file") {
                return Err(e);
            }
        }
        let mut s = self.state.lock().unwrap();
        let route = (from.to_string(), to.to_string());
        s.settings.routes.retain(|r| *r != route);
        if join {
            s.settings.routes.push(route);
        }
        s.settings.save()?;
        drop(s);
        kos_bus::log(if join { "sound.connected" } else { "sound.disconnected" }, json!({"from": from, "to": to}));
        Ok(json!(true))
    }

    fn set_buffer(&self, p: &Value) -> Result<Value> {
        let mut s = self.state.lock().unwrap();
        if p["auto"] == json!(true) {
            s.settings.auto = true;
        } else {
            let size = p["size"].as_u64().unwrap_or(0) as u32;
            if !buffer::SIZES.contains(&size) {
                return Err(Fault(format!("A buffer is one of {:?} samples.", buffer::SIZES)));
            }
            s.settings.auto = false;
            s.settings.size = size;
        }
        let (auto, size) = (s.settings.auto, s.settings.size);
        s.buffer = Buffer::new(size, auto);
        s.settings.size = s.buffer.size();
        s.settings.save()?;
        drop(s);
        self.set_up();
        self.changed();
        Ok(json!(true))
    }

    /// A line of what pw-top says, once a second for each device and app.
    fn top(&self, lines: &[Top]) {
        let mut s = self.state.lock().unwrap();
        let late: u64 = lines.iter().map(|l| l.late).sum();
        let new = late.saturating_sub(s.late);
        s.late = late;
        s.load = lines.iter().map(|l| l.load).fold(0.0, f64::max);
        let running = lines.iter().any(|l| l.running);
        let Some(size) = s.buffer.heard(new, running, Instant::now()) else { return };
        s.settings.size = size;
        let _ = s.settings.save();
        drop(s);
        self.set_up();
        kos_bus::log("sound.buffer", json!({"size": size, "why": if new > 0 { "blocks were late" } else { "quiet for a while" }}));
        self.changed();
    }
}

impl Service for Audio {
    fn call(&self, _: &Peer, method: &str, p: &Value) -> Result<Value> {
        match method {
            "state" => Ok(self.view()),
            "connect" => self.connect(text(p, "from")?, text(p, "to")?, true),
            "disconnect" => self.connect(text(p, "from")?, text(p, "to")?, false),
            "set_buffer" => self.set_buffer(p),
            "set_rate" => {
                let rate = p["rate"].as_u64().unwrap_or(1) as u32;
                if ![0, 44100, 48000, 88200, 96000, 176400, 192000].contains(&rate) {
                    return Err("Choose a sample rate from 44.1 to 192 kHz.".into());
                }
                let mut s = self.state.lock().unwrap();
                s.settings.rate = rate;
                s.settings.save()?;
                drop(s);
                self.set_up();
                self.changed();
                Ok(json!(true))
            }
            "set_default" => {
                run("wpctl", &["set-default", &id(p)?])?;
                Ok(json!(true))
            }
            "set_volume" => {
                let v = p["volume"].as_f64().ok_or("“volume” is missing.")?.clamp(0.0, 1.0);
                run("wpctl", &["set-volume", &id(p)?, &format!("{v:.3}")])?;
                Ok(json!(true))
            }
            "set_mute" => {
                run("wpctl", &["set-mute", &id(p)?, if p["mute"] == json!(true) { "1" } else { "0" }])?;
                Ok(json!(true))
            }
            _ => Err(Fault(format!("Sound has no “{method}”."))),
        }
    }
}

fn id(p: &Value) -> Result<String> {
    p["id"].as_u64().map(|i| i.to_string()).ok_or_else(|| "“id” is missing.".into())
}

#[derive(Debug, PartialEq)]
struct Top {
    running: bool,
    load: f64,
    late: u64,
}

/// `R   50   64  48000 12.0us 3.1us 0.01 0.00  2  F32P 2 48000 name`
fn top_line(line: &str) -> Option<Top> {
    let w: Vec<&str> = line.split_whitespace().collect();
    if w.len() < 9 || !["S", "I", "R", "C", "E"].contains(&w[0]) {
        return None;
    }
    w[1].parse::<u32>().ok()?; // the heading says ID here
    Some(Top { running: w[0] == "R", load: w[7].parse().unwrap_or(0.0), late: w[8].parse().ok()? })
}

/// Follows a program's output for as long as the service lives, starting it
/// again when it (or PipeWire) stops.
fn follow(program: &'static str, args: &'static [&'static str], mut read: impl FnMut(Box<dyn Read>) + Send + 'static) {
    std::thread::spawn(move || loop {
        if let Ok(mut child) = Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).spawn() {
            read(Box::new(child.stdout.take().unwrap()));
            let _ = child.kill();
            let _ = child.wait();
        }
        std::thread::sleep(Duration::from_secs(1));
    });
}

fn main() -> Result<()> {
    let hub = Hub::default();
    let mut settings = Settings::open(kos_bus::data_dir().join("sound.json"));
    let buffer = Buffer::new(settings.size, settings.auto);
    settings.size = buffer.size();
    let audio = Arc::new(Audio {
        state: Mutex::new(State { graph: Graph::default(), settings, buffer, late: 0, load: 0.0 }),
        hub: hub.clone(),
    });

    let a = audio.clone();
    follow("pw-dump", &["--monitor", "--no-colors"], move |out| {
        a.state.lock().unwrap().graph = Graph::default();
        a.set_up();
        for part in serde_json::Deserializer::from_reader(BufReader::new(out)).into_iter::<Vec<Value>>() {
            let Ok(part) = part else { break };
            if a.state.lock().unwrap().graph.take(part) {
                a.mend_routes();
                a.changed();
            }
        }
    });
    let a = audio.clone();
    follow("pw-top", &["--batch-mode"], move |out| {
        let mut seen = vec![];
        for line in BufReader::new(out).lines().map_while(|l| l.ok()) {
            match top_line(&line) {
                Some(t) => seen.push(t),
                None if !seen.is_empty() => {
                    a.top(&seen);
                    seen.clear();
                }
                None => {}
            }
        }
    });
    kos_bus::serve("audio", audio, hub, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_pw_top() {
        let t = top_line("R   50     64  48000   12.0us   3.1us  0.01  0.25    2    F32P 2 48000 test-out").unwrap();
        assert_eq!(t, Top { running: true, load: 0.25, late: 2 });
        assert_eq!(top_line("S   30      0      0    ---     ---   ---   ---     0                  Dummy-Driver").unwrap().load, 0.0);
        assert!(top_line("S   ID  QUANT   RATE    WAIT    BUSY   W/Q   B/Q  ERR FORMAT           NAME ").is_none());
    }
}
