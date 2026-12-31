//! kos-audio: looks after the system's sound.
//!
//! The sound itself is PipeWire's: one graph, one clock, every app a node in
//! it, so what goes from app to app arrives on the very sample. This service
//! never touches a sample. It keeps the graph the way the musician set it:
//! the buffer, the sample rate, which device, and which port goes to which,
//! put back when a device or app comes back. If it stops, the sound carries on.

mod buffer;
mod graph;
mod measure;
mod top;

use buffer::Buffer;
use graph::Graph;
use kos_bus::{run, text, Fault, Hub, Peer, Result, Service};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use top::{Late, Now, Top};

struct Settings {
    path: PathBuf,
    auto: bool,
    size: u32,
    rate: u32, // 0: whatever is played
    routes: Vec<(String, String)>,
    measured: Vec<Value>, // delays, as `measure` gives them, newest last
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
            measured: v["measured"].as_array().cloned().unwrap_or_default(),
        }
    }
    fn save(&self) -> Result<()> {
        let v = json!({"auto": self.auto, "buffer": self.size, "rate": self.rate, "routes": self.routes, "measured": self.measured});
        kos_bus::write_whole(&self.path, serde_json::to_string_pretty(&v)?.as_bytes())
    }
}

struct State {
    graph: Graph,
    settings: Settings,
    buffer: Buffer,
    late: u64,          // blocks that weren't ready in time, since the start
    counts: Late,
    load: f64,          // the busiest device's block, as a part of the time there is
    now: Option<Now>,   // what the engine is really doing, while something plays
    odd: u32,           // readings in a row that weren't what was asked for
    differs: Option<String>,
    locked: bool,       // Recording Lock: nothing restarts the devices
    unset: bool,        // the engine hasn't been told yet
    measuring: bool,    // nothing may change under it
}

impl State {
    fn new(settings: Settings, buffer: Buffer, locked: bool) -> State {
        State { graph: Graph::default(), settings, buffer, late: 0, counts: Late::default(), load: 0.0, now: None, odd: 0, differs: None, locked, unset: false, measuring: false }
    }
    /// Why the buffer and rate have to stay as they are, if they do.
    fn held(&self) -> Result<()> {
        if self.locked {
            return Err(LOCKED.into());
        }
        if self.measuring {
            return Err("The delay is being measured. Wait a few seconds, then try again.".into());
        }
        Ok(())
    }
    /// The rate in use, when it's left to whatever is played.
    fn rate(&self) -> u32 {
        match self.settings.rate {
            0 => self.now.as_ref().map_or(48000, |n| n.rate),
            r => r,
        }
    }
}

struct Audio {
    state: Mutex<State>,
    /// Held while the engine is asked for something, before `state`: two
    /// changes at once would each put back what the other did.
    turn: Mutex<()>,
    hub: Hub,
    /// pw-metadata, or what stands in for it in the tests.
    metadata: fn(&[&str]) -> Result<String>,
    /// There while Recording Lock is on. In the folder that's emptied when the
    /// computer stops: the lock outlives this service, but isn't found on days later.
    lock: PathBuf,
}

const LOCKED: &str = "Recording Lock is on, so nothing was changed. Turn it off in Settings › Sound first.";

/// `update: id:0 key:'clock.force-rate' value:'48000' type:''`
fn said(metadata: &str, key: &str) -> Option<u32> {
    let line = metadata.lines().find(|l| l.contains(&format!("key:'{key}'")))?;
    line.split_once("value:'")?.1.split('\'').next()?.parse().ok()
}

impl Audio {
    /// Everything the Sound panel shows.
    fn view(&self) -> Value {
        let s = self.state.lock().unwrap();
        let (size, rate) = (s.buffer.size(), s.rate());
        // Only what was measured as things are now: another buffer is another delay.
        let output = s.graph.first(false).and_then(|p| s.graph.owner(&p).map(|o| o.0.to_string()));
        let measured = s.settings.measured.iter().rfind(|m| m["buffer"] == size && m["rate"] == rate && m["node"].as_str() == output.as_deref());
        let mut v = s.graph.view();
        v["measured"] = json!(measured);
        v["measuring"] = json!(s.measuring);
        v["buffer"] = json!(size);
        v["auto"] = json!(s.settings.auto);
        v["sizes"] = json!(buffer::SIZES);
        v["rate"] = json!(s.settings.rate);
        v["buffer_ms"] = json!((f64::from(size) * 1000.0 / f64::from(rate) * 100.0).round() / 100.0);
        v["late"] = json!(s.late);
        v["load"] = json!(s.load);
        v["routes"] = json!(s.settings.routes);
        v["locked"] = json!(s.locked);
        v["now"] = json!(s.now.as_ref().map(|n| json!({"device": n.device, "buffer": n.size, "rate": n.rate, "own_rate": n.own_rate})));
        v["differs"] = json!(s.differs);
        v
    }

    /// Asks the engine for a size and a rate, and reads back that it has them.
    /// It says nothing when it won't use one (settings.c), so what it's really
    /// running at is looked at too, once a second, in `top`.
    fn ask(&self, size: u32, rate: u32) -> Result<()> {
        // One size for everyone, as an ASIO device has: no app can make another wait longer.
        let wanted = [("clock.force-quantum", size), ("clock.force-rate", rate)];
        for (key, value) in wanted {
            (self.metadata)(&["-n", "settings", "0", key, &value.to_string()])?;
        }
        let has = (self.metadata)(&["-n", "settings", "0"])?;
        match wanted.iter().find(|(key, value)| said(&has, key) != Some(*value)) {
            Some((key, _)) => Err(Fault(format!("{key} is {:?}", said(&has, key)))),
            None => Ok(()),
        }
    }

    /// Asks for something new; if that fails, for what there was.
    fn change(&self, to: (u32, u32), from: (u32, u32)) -> Result<()> {
        self.ask(to.0, to.1).map_err(|e| {
            eprintln!("kos-audio: the engine didn’t take {to:?}: {e}");
            let back = self.ask(from.0, from.1);
            self.state.lock().unwrap().unset = back.is_err();
            Fault("The sound engine didn’t take that, so the sound is as it was. Try again in a moment.".into())
        })
    }

    /// Tells an engine that has just started what it should be doing.
    fn set_up(&self) {
        let _turn = self.turn.lock().unwrap();
        self.tell_engine();
    }
    /// The same, for whoever has the turn.
    fn tell_engine(&self) {
        let (size, rate) = {
            let s = self.state.lock().unwrap();
            (s.buffer.size(), s.settings.rate)
        };
        let done = self.ask(size, rate);
        if let Err(e) = &done {
            eprintln!("kos-audio: the buffer wasn’t set: {e}");
        }
        let mut s = self.state.lock().unwrap();
        s.unset = done.is_err();
        s.buffer.settle(Instant::now());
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

    /// The engine first, then what's kept: a setting is only ever one it took.
    fn set(&self, auto: bool, buffer: Option<Buffer>, rate: u32) -> Result<()> {
        let before = {
            let s = self.state.lock().unwrap();
            (s.buffer.size(), s.settings.rate)
        };
        let size = buffer.as_ref().map_or(before.0, |b| b.size());
        self.change((size, rate), before)?;
        let mut s = self.state.lock().unwrap();
        let was = (s.settings.auto, s.settings.size, s.settings.rate);
        (s.settings.auto, s.settings.size, s.settings.rate) = (auto, size, rate);
        if let Err(e) = s.settings.save() {
            (s.settings.auto, s.settings.size, s.settings.rate) = was;
            drop(s);
            self.tell_engine();
            return Err(Fault(format!("That couldn’t be kept, so the sound is as it was: {e}")));
        }
        if let Some(b) = buffer {
            s.buffer = b;
        }
        s.buffer.settle(Instant::now());
        (s.odd, s.differs, s.unset) = (0, None, false);
        Ok(())
    }

    fn set_buffer(&self, p: &Value) -> Result<Value> {
        let _turn = self.turn.lock().unwrap();
        let (was, rate) = {
            let s = self.state.lock().unwrap();
            s.held()?;
            (s.settings.size, s.settings.rate)
        };
        let auto = p["auto"] == json!(true);
        let size = if auto { was } else { p["size"].as_u64().unwrap_or(0) as u32 };
        if !buffer::SIZES.contains(&size) {
            return Err(Fault(format!("A buffer is one of {:?} samples.", buffer::SIZES)));
        }
        let buffer = Buffer::new(size, auto);
        let size = buffer.size();
        self.set(auto, Some(buffer), rate)?;
        kos_bus::log("sound.buffer", json!({"size": size, "why": if auto { "set to Automatic" } else { "chosen" }}));
        self.changed();
        Ok(json!(true))
    }

    fn set_rate(&self, p: &Value) -> Result<Value> {
        let rate = p["rate"].as_u64().unwrap_or(1) as u32;
        if rate != 0 && !top::RATES.contains(&rate) {
            return Err("Choose a sample rate from 44.1 to 192 kHz.".into());
        }
        let _turn = self.turn.lock().unwrap();
        let auto = {
            let s = self.state.lock().unwrap();
            s.held()?;
            s.settings.auto
        };
        self.set(auto, None, rate)?;
        kos_bus::log("sound.rate", json!({"rate": rate}));
        self.changed();
        Ok(json!(true))
    }

    /// Changing the buffer or the rate restarts the devices, which leaves a
    /// hole in a take. While this is on, neither changes, whoever asks.
    fn set_lock(&self, on: bool) -> Result<Value> {
        let _turn = self.turn.lock().unwrap();
        if on {
            self.state.lock().unwrap().held().or_else(|e| if e.0 == LOCKED { Ok(()) } else { Err(e) })?;
        }
        if on {
            std::fs::write(&self.lock, "")?;
        } else if self.lock.exists() {
            std::fs::remove_file(&self.lock)?;
        }
        self.state.lock().unwrap().locked = on;
        kos_bus::log("sound.lock", json!({"on": on}));
        self.changed();
        Ok(json!(true))
    }

    /// Plays bursts of hiss out of one port and listens for them at another,
    /// with a cable between. Not for an AI: it makes a noise and listens.
    fn measure(&self, p: &Value) -> Result<Value> {
        let (out, back, size, rate, node, device) = {
            let _turn = self.turn.lock().unwrap();
            let mut s = self.state.lock().unwrap();
            s.held()?; // nor is hiss put into a take
            let named = |key: &str| p[key].as_str().map(String::from);
            let out = named("out").or_else(|| s.graph.first(false)).ok_or("No output is connected. Plug your interface in, then try again.")?;
            let back = named("in").or_else(|| s.graph.first(true)).ok_or("No input is connected. Plug your interface in, then try again.")?;
            s.graph.check(&back, &out)?;
            let (node, device) = s.graph.owner(&out).map(|(n, d)| (n.to_string(), d.to_string())).unwrap_or_default();
            s.measuring = true;
            (out, back, s.buffer.size(), s.rate(), node, device)
        };
        self.changed();
        let folder = self.lock.with_file_name("");
        let found = measure::run(&folder, rate, || self.join_measure(&out, &back));
        let mut s = self.state.lock().unwrap();
        s.measuring = false;
        let kept = found.and_then(|samples| {
            let ms = (samples as f64 * 1000.0 / f64::from(rate) * 100.0).round() / 100.0;
            let m = json!({"samples": samples, "ms": ms, "buffer": size, "rate": rate, "out": out, "in": back, "node": node, "device": device});
            let all = &mut s.settings.measured;
            all.retain(|o| ["buffer", "rate", "node"].iter().any(|k| o[*k] != m[*k]));
            all.push(m.clone());
            if all.len() > 50 {
                all.remove(0);
            }
            s.settings.save()?;
            Ok(m)
        });
        drop(s);
        self.changed();
        let m = kept?;
        kos_bus::log("sound.measured", json!({"device": m["device"], "ms": m["ms"], "buffer": size, "rate": rate}));
        Ok(m)
    }

    /// The hiss to the recorder's left, the cable to its right, then the hiss to the cable.
    fn join_measure(&self, out: &str, back: &str) -> Result<()> {
        let until = Instant::now() + Duration::from_secs(6);
        let (hiss, left, right) = loop {
            {
                let s = self.state.lock().unwrap();
                let (from, to) = (s.graph.ports_of(measure::PLAYER, true), s.graph.ports_of(measure::RECORDER, false));
                let side = |end: &str| to.iter().find(|p| p.ends_with(end)).cloned();
                if let (Some(hiss), Some(left), Some(right)) = (from.first(), side("_FL"), side("_FR")) {
                    break (hiss.clone(), left, right);
                }
            }
            if Instant::now() > until {
                return Err("The delay couldn’t be measured, as the sound engine didn’t answer. Try again.".into());
            }
            std::thread::sleep(Duration::from_millis(30));
        };
        for (from, to) in [(hiss.as_str(), left.as_str()), (back, right.as_str()), (hiss.as_str(), out)] {
            run("pw-link", &[from, to])?;
        }
        Ok(())
    }

    /// What pw-top says, once a second, of every device and app.
    fn top(&self, seen: &[Top]) {
        let _turn = self.turn.lock().unwrap();
        if self.state.lock().unwrap().unset {
            self.tell_engine();
        }
        let mut s = self.state.lock().unwrap();
        let new = s.counts.new_in(seen);
        s.late += new;
        s.load = seen.iter().map(|t| t.load).fold(0.0, f64::max);
        // The output in use, or else any device that's setting the pace.
        let mut devices: Vec<(bool, Now)> = seen
            .iter()
            .filter(|t| t.running && t.leads && t.rate > 0)
            .filter_map(|t| s.graph.device(t.id).map(|(name, chosen)| (chosen, Now { device: name.into(), size: t.size, rate: t.rate, own_rate: t.own_rate })))
            .collect();
        devices.sort_by_key(|(chosen, _)| !chosen);
        s.now = devices.into_iter().next().map(|(_, n)| n);
        // A change takes a moment, so it's only said when it stays.
        let differs = s.now.as_ref().and_then(|n| n.differs(s.buffer.size(), s.settings.rate));
        s.odd = if differs.is_some() { s.odd + 1 } else { 0 };
        let differs = differs.filter(|_| s.odd > 3);
        let news = differs != s.differs;
        s.differs = differs;

        let was = s.buffer.size();
        let running = seen.iter().any(|t| t.running) && s.held().is_ok();
        let grown = s.buffer.heard(new, running, Instant::now());
        let rate = s.settings.rate;
        drop(s);
        let Some(size) = grown else {
            if news {
                self.changed();
            }
            return;
        };
        let done = self.change((size, rate), (was, rate));
        let mut s = self.state.lock().unwrap();
        if done.is_err() {
            s.buffer.stay_at(was, Instant::now());
            return;
        }
        s.settings.size = size;
        let _ = s.settings.save();
        drop(s);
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
            "set_rate" => self.set_rate(p),
            "measure" => self.measure(p),
            "set_lock" => self.set_lock(p["on"] == json!(true)),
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
    let lock = kos_bus::socket("audio").with_file_name("recording-lock");
    let locked = lock.exists();
    let buffer = if locked { Buffer::as_it_was(settings.size, settings.auto) } else { Buffer::new(settings.size, settings.auto) };
    settings.size = buffer.size();
    let audio = Arc::new(Audio {
        state: Mutex::new(State::new(settings, buffer, locked)),
        turn: Mutex::default(),
        hub: hub.clone(),
        metadata: |args| run("pw-metadata", args),
        lock,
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
            if top::heading(&line) && !seen.is_empty() {
                a.top(&seen);
                seen.clear();
            }
            seen.extend(top::line(&line));
        }
    });
    kos_bus::serve("audio", audio, hub, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    thread_local! {
        /// An engine that keeps what it's told, but not what's in REFUSES.
        static ENGINE: RefCell<BTreeMap<String, String>> = RefCell::default();
        static REFUSES: RefCell<Vec<&'static str>> = RefCell::default();
    }
    fn engine(args: &[&str]) -> Result<String> {
        if let [_, _, _, key, value] = args {
            if !REFUSES.with_borrow(|r| r.contains(value)) {
                ENGINE.with_borrow_mut(|e| e.insert(key.to_string(), value.to_string()));
            }
            return Ok(String::new()); // as pw-metadata does, taken or not
        }
        Ok(ENGINE.with_borrow(|e| e.iter().map(|(k, v)| format!("update: id:0 key:'{k}' value:'{v}' type:''\n")).collect()))
    }

    fn audio(name: &str) -> Audio {
        REFUSES.with_borrow_mut(|r| r.clear());
        let at = std::env::temp_dir().join(format!("kos-audio-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&at).unwrap();
        let _ = std::fs::remove_file(at.join("sound.json"));
        let settings = Settings::open(at.join("sound.json"));
        let a = Audio { state: Mutex::new(State::new(settings, Buffer::new(64, true), false)), turn: Mutex::default(), hub: Hub::default(), metadata: engine, lock: at.join("lock") };
        a.set_up();
        a
    }
    fn kept(a: &Audio) -> Value {
        kos_bus::read_json(&a.state.lock().unwrap().settings.path).unwrap_or(Value::Null)
    }
    fn has(key: &str) -> String {
        ENGINE.with_borrow(|e| e[key].clone())
    }

    #[test]
    fn a_rate_the_engine_didnt_take_isnt_said_to_be_set() {
        let a = audio("rate");
        a.set_rate(&json!({"rate": 44100})).unwrap();
        assert_eq!((has("clock.force-rate").as_str(), &kept(&a)["rate"]), ("44100", &json!(44100)));
        REFUSES.with_borrow_mut(|r| r.push("96000"));
        assert!(a.set_rate(&json!({"rate": 96000})).unwrap_err().0.contains("as it was"));
        assert_eq!((a.view()["rate"].clone(), kept(&a)["rate"].clone()), (json!(44100), json!(44100)));
        assert!(a.set_rate(&json!({"rate": 12345})).is_err());
    }

    #[test]
    fn a_buffer_the_engine_didnt_take_is_put_back_whole() {
        let a = audio("buffer");
        REFUSES.with_borrow_mut(|r| r.push("256"));
        assert!(a.set_buffer(&json!({"size": 256})).is_err());
        let v = a.view();
        assert_eq!((v["buffer"].clone(), v["auto"].clone(), has("clock.force-quantum").as_str()), (json!(64), json!(true), "64"));
        a.set_buffer(&json!({"size": 128})).unwrap();
        assert_eq!((a.view()["buffer"].clone(), a.view()["auto"].clone(), kept(&a)["buffer"].clone()), (json!(128), json!(false), json!(128)));
    }

    #[test]
    fn nothing_changes_while_recording_is_locked() {
        let a = audio("lock");
        a.set_lock(true).unwrap();
        assert!(a.set_buffer(&json!({"size": 256})).unwrap_err().0.contains("Recording Lock"));
        assert!(a.set_rate(&json!({"rate": 96000})).unwrap_err().0.contains("Recording Lock"));
        // Late blocks are counted, but the buffer stays.
        a.state.lock().unwrap().buffer = Buffer::new(64, true);
        let card = |late| [top::line(&format!("R 50 64 48000 1us 1us 0.1 0.1 {late} S32LE 2 48000 card")).unwrap()];
        a.top(&card(0));
        a.top(&card(30));
        assert_eq!((a.view()["buffer"].clone(), a.view()["late"].clone()), (json!(64), json!(30)));
        a.set_lock(false).unwrap();
        a.top(&card(60));
        assert_eq!(a.view()["buffer"], json!(128));
        assert_eq!(has("clock.force-quantum"), "128");
    }

    #[test]
    fn says_what_the_engine_is_really_doing() {
        let a = audio("now");
        let node = json!({"id": 50, "type": "PipeWire:Interface:Node", "info": {"state": "running", "props": {"node.name": "card", "node.description": "Studio Interface", "media.class": "Audio/Sink"}}});
        a.state.lock().unwrap().graph.take(vec![node]);
        a.set_rate(&json!({"rate": 96000})).unwrap();
        let card = [top::line("R 50 64 48000 1us 1us 0.1 0.1 0 S32LE 2 48000 card").unwrap()];
        a.top(&card);
        assert_eq!(a.view()["now"]["rate"], json!(48000));
        assert_eq!(a.view()["differs"], Value::Null, "it may still be changing");
        for _ in 0..3 {
            a.top(&card);
        }
        assert!(a.view()["differs"].as_str().unwrap().contains("48 kHz, not the 96 kHz"));
        a.set_rate(&json!({"rate": 48000})).unwrap();
        assert_eq!(a.view()["differs"], Value::Null);
    }
}
