//! kos-bus: how KalibreOS's services talk to each other.
//!
//! Each service is a process of its own with one Unix socket. A message is a
//! line of JSON (JSON-RPC 2.0). Nothing is shared but the messages, so any
//! service can crash, restart or be swapped for another without the rest.
//! docs/ARCHITECTURE.md says who talks to whom.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The longest message taken: a sender can't fill a service's memory.
const LONGEST: u64 = 16 * 1024 * 1024;

/// What went wrong, in words someone can act on.
#[derive(Clone, PartialEq)]
pub struct Fault(pub String);

pub type Result<T> = std::result::Result<T, Fault>;

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
// The same words when a program ends with one.
impl std::fmt::Debug for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Fault {}
impl From<&str> for Fault {
    fn from(s: &str) -> Self {
        Fault(s.into())
    }
}
impl From<String> for Fault {
    fn from(s: String) -> Self {
        Fault(s)
    }
}
impl From<std::io::Error> for Fault {
    fn from(e: std::io::Error) -> Self {
        Fault(e.to_string())
    }
}
impl From<serde_json::Error> for Fault {
    fn from(e: serde_json::Error) -> Self {
        Fault(e.to_string())
    }
}

/// Who is calling, as the kernel says (it can't be made up).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Peer {
    pub pid: i32,
    pub uid: u32,
}

impl Peer {
    pub fn me() -> Peer {
        Peer { pid: std::process::id() as i32, uid: unsafe { libc::getuid() } }
    }
    /// The program's name, for the activity log.
    pub fn program(&self) -> String {
        std::fs::read_link(format!("/proc/{}/exe", self.pid))
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            // Another person's program can't be looked into, only which service it is.
            .or_else(|| service(&std::fs::read_to_string(format!("/proc/{}/cgroup", self.pid)).ok()?))
            .unwrap_or_else(|| "unknown".into())
    }
}

/// The service a program was started as, from its /proc/PID/cgroup.
fn service(cgroup: &str) -> Option<String> {
    let last = cgroup.trim().rsplit('/').next()?;
    let name = last.strip_suffix(".service").or_else(|| last.strip_suffix(".scope"))?;
    Some(name.into())
}

pub trait Service: Send + Sync + 'static {
    fn call(&self, peer: &Peer, method: &str, params: &Value) -> Result<Value>;
}

/// Tells everyone who subscribed that something changed.
#[derive(Clone, Default)]
pub struct Hub(Arc<Mutex<Vec<Arc<Mutex<UnixStream>>>>>);

impl Hub {
    pub fn tell(&self, event: &str, params: Value) {
        let line = format!("{}\n", json!({"jsonrpc": "2.0", "method": event, "params": params}));
        self.0.lock().unwrap().retain(|s| s.lock().unwrap().write_all(line.as_bytes()).is_ok());
    }
    fn add(&self, s: Arc<Mutex<UnixStream>>) {
        self.0.lock().unwrap().push(s);
    }
}

/// Where a service's socket is. The system's own services are in
/// /run/kalibre, the person's in their own runtime folder, which nobody else
/// can open and no sandboxed app can see. KOS_RUN puts them all elsewhere
/// (the tests).
pub fn socket(name: &str) -> PathBuf {
    if let Some(dir) = std::env::var_os("KOS_RUN") {
        return PathBuf::from(dir).join(format!("{name}.sock"));
    }
    let dir = match name {
        "log" | "system" => PathBuf::from("/run/kalibre"),
        _ => runtime_dir().join("kalibre"),
    };
    dir.join(format!("{name}.sock"))
}

pub fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("/run/user/{}", unsafe { libc::getuid() })))
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| "/".into())
}

/// The person's own KalibreOS files: their set-up, grants and index.
pub fn data_dir() -> PathBuf {
    std::env::var_os("KOS_DATA").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share/kalibre"))
}

/// Writes a whole file or nothing: a power cut leaves the old one.
pub fn write_whole(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let part = path.with_extension("part");
    let mut f = std::fs::File::create(&part)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    std::fs::rename(&part, path)?;
    Ok(())
}

pub fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Runs a service until it's stopped. `everyone` lets other users' programs
/// connect (the service then checks `peer.uid` itself).
pub fn serve(name: &str, service: Arc<dyn Service>, hub: Hub, everyone: bool) -> Result<()> {
    let path = socket(name);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path)?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(if everyone { 0o666 } else { 0o600 }))?;
    ready();
    eprintln!("kos-{name}: listening on {}", path.display());
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let (service, hub) = (service.clone(), hub.clone());
        std::thread::spawn(move || {
            let _ = talk(stream, service, hub);
        });
    }
    Ok(())
}

/// Tells systemd the service is up (Type=notify).
fn ready() {
    if let Some(to) = std::env::var_os("NOTIFY_SOCKET") {
        if let Ok(s) = std::os::unix::net::UnixDatagram::unbound() {
            let _ = s.send_to(b"READY=1", to);
        }
    }
}

fn peer_of(stream: &UnixStream) -> Result<Peer> {
    let mut cred = libc::ucred { pid: 0, uid: 0, gid: 0 };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    let ok = unsafe {
        libc::getsockopt(stream.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, &mut cred as *mut _ as *mut _, &mut len)
    };
    if ok != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(Peer { pid: cred.pid, uid: cred.uid })
}

/// One line, or None at the end or when it's longer than any message should be.
fn line(from: &mut impl BufRead) -> Option<String> {
    let mut s = String::new();
    match from.take(LONGEST).read_line(&mut s) {
        Ok(n) if n > 0 && s.ends_with('\n') => Some(s),
        _ => None,
    }
}

fn talk(stream: UnixStream, service: Arc<dyn Service>, hub: Hub) -> Result<()> {
    let peer = peer_of(&stream)?;
    let mut reader = BufReader::new(stream.try_clone()?);
    // A program that stops reading loses its place, rather than holding a service up.
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let writer = Arc::new(Mutex::new(stream));
    while let Some(text) = line(&mut reader) {
        let Ok(msg) = serde_json::from_str::<Value>(&text) else { continue };
        let id = msg["id"].clone();
        let method = msg["method"].as_str().unwrap_or("").to_string();
        if method == "subscribe" {
            hub.add(writer.clone());
            say(&writer, &json!({"jsonrpc": "2.0", "id": id, "result": true}))?;
            continue;
        }
        // Each call on a thread of its own: one that waits (a question to the
        // person) doesn't keep the others on the same socket waiting.
        let (service, writer) = (service.clone(), writer.clone());
        std::thread::spawn(move || {
            let answer = match service.call(&peer, &method, &msg["params"]) {
                Ok(v) => json!({"jsonrpc": "2.0", "id": id, "result": v}),
                Err(e) => json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32000, "message": e.0}}),
            };
            if !id.is_null() {
                let _ = say(&writer, &answer);
            }
        });
    }
    Ok(())
}

fn say(to: &Arc<Mutex<UnixStream>>, msg: &Value) -> Result<()> {
    to.lock().unwrap().write_all(format!("{msg}\n").as_bytes())?;
    Ok(())
}

/// Asks a service something and waits for its answer.
pub fn call(name: &str, method: &str, params: Value) -> Result<Value> {
    let mut s = UnixStream::connect(socket(name))
        .map_err(|_| Fault(format!("The {name} service isn’t running. It starts again by itself; try again in a moment.")))?;
    s.write_all(format!("{}\n", json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})).as_bytes())?;
    let mut r = BufReader::new(s);
    let text = line(&mut r).ok_or_else(|| Fault(format!("The {name} service stopped before it answered. Try again.")))?;
    let v: Value = serde_json::from_str(&text)?;
    match v.get("error") {
        Some(e) => Err(Fault(e["message"].as_str().unwrap_or("It didn’t work.").into())),
        None => Ok(v["result"].clone()),
    }
}

/// Puts a line in the activity log. Never stops what's being logged from
/// working, but says so when it can't.
pub fn log(what: &str, detail: Value) {
    if let Err(e) = call("log", "append", json!({"what": what, "detail": detail})) {
        eprintln!("not logged ({e}): {what} {detail}");
    }
}

/// A text parameter that has to be there.
pub fn text<'a>(params: &'a Value, key: &str) -> Result<&'a str> {
    params[key].as_str().filter(|s| !s.is_empty()).ok_or_else(|| Fault(format!("“{key}” is missing.")))
}

/// Is a program there to run?
pub fn on_path(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
}

/// Runs a program and gives what it wrote, or what it said was wrong.
pub fn run(program: &str, args: &[&str]) -> Result<String> {
    let out = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| Fault(format!("Couldn’t start {program}: {e}.")))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(Fault(format!("{program} failed: {}", why.trim().lines().last().unwrap_or("no reason given"))));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_a_service_by_its_place() {
        let place = |s: &str| service(&format!("0::/user.slice/user-1000.slice/user@1000.service/{s}\n"));
        assert_eq!(place("app.slice/kos-apps.service").as_deref(), Some("kos-apps"));
        assert_eq!(place("app.slice/kalibre-app-windows.notes-5.scope").as_deref(), Some("kalibre-app-windows.notes-5"));
        assert_eq!(service("0::/\n"), None);
        // Someone else's program is named all the same (pid 1 is root's).
        if unsafe { libc::getuid() } != 0 && std::fs::read_to_string("/proc/1/cgroup").is_ok_and(|c| service(&c).is_some()) {
            assert_ne!(Peer { pid: 1, uid: 0 }.program(), "unknown");
        }
    }

    struct Echo;
    impl Service for Echo {
        fn call(&self, peer: &Peer, method: &str, params: &Value) -> Result<Value> {
            match method {
                "echo" => Ok(json!({"got": params, "uid": peer.uid})),
                "slow" => {
                    std::thread::sleep(Duration::from_millis(300));
                    Ok(json!("slow"))
                }
                _ => Err("No such method.".into()),
            }
        }
    }

    #[test]
    fn a_service_answers_tells_and_says_what_is_wrong() {
        let dir = std::env::temp_dir().join(format!("kos-bus-{}", std::process::id()));
        std::env::set_var("KOS_RUN", &dir);
        let hub = Hub::default();
        let h = hub.clone();
        std::thread::spawn(move || serve("echo", Arc::new(Echo), h, false));
        while !socket("echo").exists() {
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(20));

        let v = call("echo", "echo", json!({"a": 1})).unwrap();
        assert_eq!(v["got"]["a"], 1);
        assert_eq!(v["uid"], unsafe { libc::getuid() });
        assert_eq!(call("echo", "nope", json!({})).unwrap_err().0, "No such method.");
        assert!(call("missing", "x", json!({})).unwrap_err().0.contains("isn’t running"));

        // Two on one socket: the quick one isn't kept waiting by the slow one.
        let mut s = UnixStream::connect(socket("echo")).unwrap();
        s.write_all(b"{\"id\":1,\"method\":\"slow\"}\n{\"id\":2,\"method\":\"echo\"}\nnot json\n").unwrap();
        let mut r = BufReader::new(s.try_clone().unwrap());
        assert!(line(&mut r).unwrap().contains("\"id\":2"));
        assert!(line(&mut r).unwrap().contains("\"id\":1"));

        s.write_all(b"{\"id\":3,\"method\":\"subscribe\"}\n").unwrap();
        assert!(line(&mut r).unwrap().contains("\"id\":3"));
        hub.tell("changed", json!({"n": 7}));
        assert!(line(&mut r).unwrap().contains("\"n\":7"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
