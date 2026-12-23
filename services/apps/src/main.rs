//! kos-apps: what's installed, and starting it.
//!
//! Every app starts here, inside walls (sandbox.rs), with what the person
//! allowed (kos-permit) and nothing else. Native, Linux, Windows and web apps,
//! development containers and plug-ins all go through the same door.

mod app;
mod plugins;
mod sandbox;
mod window;

use app::{App, Kind};
use kos_bus::{text, Fault, Hub, Peer, Result, Service};
use sandbox::Place;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

struct Running {
    app: String,
    name: String,
    kind: Kind,
    pid: u32,
}

struct Apps {
    system: PathBuf,
    own: PathBuf,
    running: Mutex<BTreeMap<u64, Running>>,
    next: Mutex<u64>,
    hub: Hub,
}

fn env(key: &str) -> Option<String> {
    std::env::var(key).ok()
}

impl Apps {
    fn all(&self) -> Vec<App> {
        let mut all = app::load(&[self.system.clone(), self.own.clone()]);
        all.extend(flatpaks());
        all
    }

    fn find(&self, id: &str) -> Result<App> {
        if id.starts_with("plugin.") {
            let here = self.plugins().iter().filter_map(plugins::as_app).find(|a| a.id == id);
            return here.ok_or_else(|| "That plug-in isn’t installed any more.".into());
        }
        self.all().into_iter().find(|a| a.id == id).ok_or_else(|| Fault(format!("There’s no app called “{id}”.")))
    }

    fn plugins(&self) -> Vec<Value> {
        plugins::scan(&kos_bus::home(), Path::new("/run/current-system/sw"))
    }

    fn list(&self) -> Value {
        let running = self.running.lock().unwrap();
        let open: BTreeSet<&str> = running.values().map(|r| r.app.as_str()).collect();
        json!(self
            .all()
            .iter()
            .map(|a| {
                let asks: Vec<Value> = a.asks().iter().map(|(p, why)| json!({"permission": p, "reason": why})).collect();
                json!({"id": a.id, "name": a.name, "kind": a.kind, "about": a.about, "icon": a.icon, "opens": a.opens,
                       "in_bar": a.in_bar, "running": open.contains(a.id.as_str()), "asks": asks,
                       "added": a.kind == Kind::Flatpak || self.own.join(format!("{}.toml", a.id)).exists()})
            })
            .collect::<Vec<_>>())
    }

    /// Asks for each thing the app wants. Answers already given come straight back.
    fn permissions(&self, a: &App) -> Result<BTreeSet<String>> {
        let mut allowed = BTreeSet::new();
        for (permission, reason) in a.asks() {
            let q = json!({"app": a.id, "name": a.name, "permission": permission, "reason": reason});
            if kos_bus::call("permit", "ask", q)?["answer"] == json!("allow") {
                allowed.insert(permission);
            }
        }
        Ok(allowed)
    }

    fn open(self: &Arc<Self>, id: &str, files: Vec<PathBuf>) -> Result<Value> {
        let a = self.find(id)?;
        for f in &files {
            if !f.is_absolute() || !f.is_file() {
                return Err(Fault(format!("“{}” isn’t there any more.", f.display())));
            }
        }
        let allowed = self.permissions(&a)?;
        let home = kos_bus::home();
        let place = Place {
            app_home: kos_bus::data_dir().join("homes").join(&a.id),
            home,
            runtime: kos_bus::runtime_dir(),
            wayland: env("WAYLAND_DISPLAY").unwrap_or_default(),
            display: env("DISPLAY").unwrap_or_default(),
            dark: sandbox::dark(kos_bus::read_json(&kos_bus::data_dir().join("look.json"))),
        };
        std::fs::create_dir_all(&place.app_home)?;
        let inside = match a.kind {
            // These two bring walls of their own; ours would stop theirs being built.
            Kind::Flatpak => flatpak(&a, &allowed, &place, &files),
            Kind::Container => a.exec.clone(),
            _ => ["bwrap".to_string()].into_iter().chain(sandbox::walls(&a, &allowed, &files, &place, &env)).collect(),
        };
        let n = {
            let mut n = self.next.lock().unwrap();
            *n += 1;
            *n
        };
        let words = limits(&a, n).into_iter().chain(inside).collect::<Vec<_>>();
        // Its walls go when the thread that put them up does (--die-with-parent
        // means the thread, not the program), so the one that waits for it to
        // end is the one that starts it.
        let (started, start) = std::sync::mpsc::channel();
        let (go, gone_on) = std::sync::mpsc::channel::<()>();
        let me = self.clone();
        let (its_id, its_name, kind) = (a.id.clone(), a.name.clone(), a.kind);
        std::thread::spawn(move || {
            let mut child = match Command::new(&words[0]).args(&words[1..]).stdin(Stdio::null()).spawn() {
                Ok(c) => c,
                Err(e) => return drop(started.send(Err(e))),
            };
            let _ = started.send(Ok(child.id()));
            // Not said to be closed before it's said to be open.
            let _ = gone_on.recv();
            let ended = child.wait().ok();
            me.running.lock().unwrap().remove(&n);
            let crashed = ended.is_some_and(|e| crashed(kind, e.success(), e.code()));
            kos_bus::log(if crashed { "app.crashed" } else { "app.closed" }, json!({"app": its_id, "name": its_name, "code": ended.and_then(|e| e.code())}));
            me.hub.tell("closed", json!({"app": its_id, "name": its_name, "run": n, "crashed": crashed}));
        });
        let pid = start.recv().map_err(|_| Fault(format!("{} couldn’t be started.", a.name)))?.map_err(|e| Fault(format!("{} couldn’t be started: {e}.", a.name)))?;
        self.running.lock().unwrap().insert(n, Running { app: a.id.clone(), name: a.name.clone(), kind: a.kind, pid });
        kos_bus::log("app.opened", json!({"app": a.id, "name": a.name, "allowed": allowed, "files": files}));
        let ready = place.app_home.join(".wine/kalibre-ready");
        let first = a.kind == Kind::Windows && !ready.exists();
        self.hub.tell("opened", json!({"app": a.id, "name": a.name, "run": n, "first": first}));
        drop(go);
        if first {
            // kos-wine sets Windows up out of sight; what it's waiting for is said.
            let (me, id) = (self.clone(), a.id.clone());
            std::thread::spawn(move || {
                while !ready.exists() && me.running.lock().unwrap().contains_key(&n) {
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
                me.hub.tell("ready", json!({"app": id, "run": n}));
            });
        }
        Ok(json!({"run": n}))
    }

    fn close(&self, run: u64) -> Result<Value> {
        let running = self.running.lock().unwrap();
        let r = running.get(&run).ok_or("It’s already closed.")?;
        Command::new("kill").arg(r.pid.to_string()).status()?;
        Ok(json!(true))
    }

    /// Adds a Windows program, a Linux app in one file, one from Flathub, a web page or a container.
    fn add(&self, p: &Value) -> Result<Value> {
        let what = text(p, "what")?;
        if is_on_flathub(what) {
            return self.fetch(what);
        }
        let a = made_from(what, p["name"].as_str())?;
        a.check()?;
        if self.all().iter().any(|b| b.id == a.id) {
            return Err(Fault(format!("{} is already installed.", a.name)));
        }
        let words = toml::to_string(&a).map_err(|e| Fault(e.to_string()))?;
        if a.kind == Kind::Linux {
            // Its own copy, so tidying Downloads doesn't take the app away.
            let kept = kos_bus::data_dir().join("homes").join(&a.id).join("app");
            std::fs::create_dir_all(kept.parent().unwrap())?;
            std::fs::copy(what, &kept)?;
        }
        kos_bus::write_whole(&self.own.join(format!("{}.toml", a.id)), words.as_bytes())?;
        kos_bus::log("app.added", json!({"app": a.id, "name": a.name, "from": what}));
        self.hub.tell("changed", json!({}));
        Ok(json!({"id": a.id, "name": a.name}))
    }

    /// Brings an app from Flathub. Only for this person, so it needs no password.
    fn fetch(&self, id: &str) -> Result<Value> {
        if flatpaks().iter().any(|a| a.id == id) {
            return Err(Fault(format!("{id} is already installed.")));
        }
        kos_bus::run("flatpak", &["install", "--user", "--noninteractive", "flathub", id])
            .map_err(|e| Fault(format!("{id} didn’t come from Flathub. Check the name and the network, then try again. ({e})")))?;
        let name = flatpaks().into_iter().find(|a| a.id == id).map(|a| a.name).unwrap_or_else(|| id.into());
        kos_bus::log("app.added", json!({"app": id, "name": name, "from": "Flathub"}));
        self.hub.tell("changed", json!({}));
        Ok(json!({"id": id, "name": name}))
    }

    /// Opens a program that was double-clicked, adding it the first time.
    fn open_program(self: &Arc<Self>, path: &Path) -> Result<Value> {
        let what = path.to_string_lossy();
        let a = made_from(&what, None)?;
        if !self.all().iter().any(|b| b.id == a.id) {
            self.add(&json!({"what": what}))?;
        }
        self.open(&a.id, vec![])
    }

    /// Takes an app out. What it kept goes to the Bin, not away.
    fn remove(&self, id: &str) -> Result<Value> {
        let a = self.find(id)?;
        if a.kind == Kind::Flatpak {
            kos_bus::run("flatpak", &["uninstall", "--user", "--noninteractive", id])?;
            return self.removed(&a, &kos_bus::home().join(".var/app").join(id));
        }
        let file = self.own.join(format!("{id}.toml"));
        if !file.exists() {
            return Err(Fault(format!("{} is part of KalibreOS and stays.", a.name)));
        }
        std::fs::remove_file(file)?;
        self.removed(&a, &kos_bus::data_dir().join("homes").join(id))
    }

    fn removed(&self, a: &App, kept: &Path) -> Result<Value> {
        if kept.exists() {
            kos_bus::run("gio", &["trash", &kept.to_string_lossy()])?;
        }
        let _ = kos_bus::call("permit", "forget", json!({"app": a.id}));
        kos_bus::log("app.removed", json!({"app": a.id, "name": a.name}));
        self.hub.tell("changed", json!({}));
        Ok(json!(true))
    }
}

/// No app can use up the computer: each has a share, and when memory runs
/// short the greedy one is stopped, not the sound.
fn limits(a: &App, n: u64) -> Vec<String> {
    // Always there in KalibreOS; not where the services are only being tried.
    if !kos_bus::runtime_dir().join("systemd/private").exists() {
        return vec!["env".into()];
    }
    scope(a, n)
}

fn scope(a: &App, n: u64) -> Vec<String> {
    let mut w: Vec<String> =
        ["systemd-run", "--user", "--scope", "--quiet", "--collect", "--expand-environment=no", "--slice=kalibre-apps.slice"].map(String::from).into();
    w.push(format!("--unit=kalibre-app-{}-{n}", a.id));
    for p in ["MemoryHigh=70%", "MemoryMax=80%", "TasksMax=4096", "OOMPolicy=kill"] {
        w.extend(["-p".into(), p.into()]);
    }
    w.push("--".into());
    w
}

fn slug(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-")
}

fn made_from(what: &str, name: Option<&str>) -> Result<App> {
    let mut a = App::default();
    if let Some(host) = what.strip_prefix("https://") {
        let host = host.split('/').next().unwrap_or("").to_string();
        a.kind = Kind::Web;
        a.name = name.map(String::from).unwrap_or_else(|| host.clone());
        a.id = format!("web.{}", slug(&host));
        a.exec = vec![what.into()];
        a.wants.network = Some(format!("It’s a web page: it comes from {host}."));
        a.wants.microphone = Some("For pages that record.".into());
        return Ok(a);
    }
    if what.starts_with("http://") {
        return Err("Web apps need an address that starts with https://.".into());
    }
    if let Some(image) = what.strip_prefix("container:") {
        a.kind = Kind::Container;
        a.name = name.map(String::from).unwrap_or_else(|| format!("{image} (container)"));
        a.id = format!("container.{}", slug(&a.name));
        let named = slug(&a.name);
        a.exec = ["kos-container", &named, image].map(String::from).into();
        return Ok(a);
    }
    let path = Path::new(what);
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    a.name = name.map(String::from).unwrap_or_else(|| stem.clone());
    if !path.is_file() {
        return Err(Fault(format!("“{what}” isn’t there.")));
    }
    match path.extension().map(|e| e.to_string_lossy().to_lowercase()).as_deref() {
        Some("exe" | "msi") => {
            a.kind = Kind::Windows;
            a.id = format!("windows.{}", slug(&a.name));
            a.exec = vec![what.into()];
            a.wants.midi = true;
            a.wants.network = Some("Windows programs often check a licence.".into());
            a.wants.microphone = Some("To record.".into());
            Ok(a)
        }
        Some("appimage") => {
            a.kind = Kind::Linux;
            a.id = format!("linux.{}", slug(&a.name));
            let home = kos_bus::home();
            a.exec = vec!["appimage-run".into(), home.join("app").to_string_lossy().into_owned()];
            a.wants.midi = true;
            a.wants.network = Some("The app didn’t say why.".into());
            a.wants.microphone = Some("To record.".into());
            a.wants.files.insert("Documents".into(), "To open and save your work.".into());
            Ok(a)
        }
        _ => Err("KalibreOS can add a Windows program (.exe or .msi), a Linux app (.AppImage), a web address, or an app on Flathub by its whole name, such as org.blender.Blender.".into()),
    }
}

/// Is it a program itself, not something a program opens?
fn is_a_program(end: &str) -> bool {
    matches!(end, "exe" | "msi" | "appimage")
}

/// Is it an app's name on Flathub, as org.blender.Blender is?
fn is_on_flathub(what: &str) -> bool {
    let parts: Vec<&str> = what.split('.').collect();
    parts.len() >= 3
        && parts.iter().all(|p| p.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        && !is_a_program(&parts[parts.len() - 1].to_lowercase())
}

fn flatpaks() -> Vec<App> {
    if !kos_bus::on_path("flatpak") {
        return vec![];
    }
    let out = kos_bus::run("flatpak", &["list", "--user", "--app", "--columns=application,name,description"]).unwrap_or_default();
    out.lines()
        .filter_map(|l| {
            let mut w = l.split('\t');
            let id = w.next()?.trim().to_string();
            let mut a = App { name: w.next()?.trim().into(), about: w.next().unwrap_or("").trim().into(), ..Default::default() };
            a.exec = vec![id.clone()];
            a.icon = id.clone();
            a.id = id;
            a.kind = Kind::Flatpak;
            a.wants.network = Some("The app didn’t say why.".into());
            a.wants.microphone = Some("To record.".into());
            a.wants.camera = Some("The app didn’t say why.".into());
            a.wants.files.insert("Documents".into(), "To open and save your work.".into());
            a.check().ok().map(|_| a)
        })
        .collect()
}

/// A crash is said; being closed isn't one.
fn crashed(kind: Kind, well: bool, code: Option<i32>) -> bool {
    match kind {
        // Its window ends as the last thing typed in it did; 230 is the window itself failing.
        Kind::Container => matches!(code, None | Some(230)),
        _ => !well && code != Some(143),
    }
}

/// Flatpak has its own walls; this makes them say what the person said.
fn flatpak(a: &App, allowed: &BTreeSet<String>, at: &Place, files: &[PathBuf]) -> Vec<String> {
    let mut w: Vec<String> = ["flatpak", "run", "--nosocket=pulseaudio", "--nofilesystem=xdg-run/pipewire-0", "--nofilesystem=home", "--nofilesystem=host"]
        .map(String::from)
        .into();
    let has = |p: &str| allowed.contains(p);
    w.push(if has("network") { "--share=network" } else { "--unshare=network" }.into());
    w.push(if has("camera") { "--device=all" } else { "--nodevice=all" }.into());
    w.push("--device=dri".into());
    let sound = if has("microphone") { "sound-record-pulse" } else { "sound-play-pulse" };
    w.push(format!("--filesystem=xdg-run/kalibre/{sound}"));
    w.push(format!("--env=PULSE_SERVER=unix:{}", at.runtime.join("kalibre").join(sound).display()));
    for p in a.wants.files.keys().filter(|p| has(&format!("files:{p}"))) {
        w.push(format!("--filesystem={}", at.home.join(p).display()));
    }
    w.push("--file-forwarding".into());
    w.push(a.exec[0].clone());
    for f in files {
        w.extend(["@@".into(), f.to_string_lossy().into_owned(), "@@".into()]);
    }
    w
}

struct Door(Arc<Apps>);
impl Service for Door {
    fn call(&self, _: &Peer, method: &str, p: &Value) -> Result<Value> {
        let apps = &self.0;
        match method {
            "list" => Ok(apps.list()),
            "open" => {
                let files = p["files"].as_array().into_iter().flatten().filter_map(|f| f.as_str().map(PathBuf::from)).collect();
                apps.open(text(p, "id")?, files)
            }
            // The app for a file, by its ending: the first that says it opens it.
            "open_file" => {
                let path = PathBuf::from(text(p, "path")?);
                let end = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
                if is_a_program(&end) {
                    // Only a person's double-click adds one: an AI's “open” doesn't.
                    if p["add"] != json!(true) {
                        return Err("It’s an app. Add it in Settings › Apps.".into());
                    }
                    return apps.open_program(&path);
                }
                let a = apps.all().into_iter().find(|a| a.opens.contains(&end));
                let a = a.ok_or_else(|| Fault(format!("No app opens .{end} files. Add one in Settings › Apps.")))?;
                apps.open(&a.id, vec![path])
            }
            "running" => Ok(json!(apps.running.lock().unwrap().iter()
                .map(|(n, r)| json!({"run": n, "app": r.app, "name": r.name, "kind": r.kind, "pid": r.pid})).collect::<Vec<_>>())),
            "close" => apps.close(p["run"].as_u64().ok_or("“run” is missing.")?),
            "add" => apps.add(p),
            "remove" => apps.remove(text(p, "id")?),
            "plugins" => Ok(json!(apps.plugins().iter()
                .filter_map(|v| { let mut v = v.clone(); v["id"] = json!(plugins::as_app(&v)?.id); Some(v) }).collect::<Vec<_>>())),
            _ => Err(Fault(format!("Apps has no “{method}”."))),
        }
    }
}

fn main() -> Result<()> {
    let hub = Hub::default();
    let run = kos_bus::runtime_dir().join("kalibre");
    std::fs::create_dir_all(&run)?;
    let _door = window::door(&run.join("window")).map_err(|e| eprintln!("kos-apps: {e}"));
    let apps = Arc::new(Apps {
        system: env("KOS_APPS").map(PathBuf::from).unwrap_or("/run/current-system/sw/share/kalibre/apps".into()),
        own: kos_bus::data_dir().join("apps"),
        running: Mutex::default(),
        next: Mutex::new(0),
        hub: hub.clone(),
    });
    kos_bus::serve("apps", Arc::new(Door(apps)), hub, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_an_app_of_what_its_given() {
        let web = made_from("https://www.soundtrap.com/studio", Some("Soundtrap")).unwrap();
        assert_eq!((web.id.as_str(), web.kind), ("web.www-soundtrap-com", Kind::Web));
        assert!(made_from("http://x.com", None).unwrap_err().0.contains("https"));
        let exe = std::env::temp_dir().join(format!("My Synth {}.exe", std::process::id()));
        std::fs::write(&exe, "MZ").unwrap();
        let a = made_from(&exe.to_string_lossy(), Some("My Synth!")).unwrap();
        assert_eq!((a.id.as_str(), a.kind), ("windows.my-synth", Kind::Windows));
        assert!(a.check().is_ok() && toml::from_str::<App>(&toml::to_string(&a).unwrap()).is_ok());
        assert!(made_from("/nowhere/x.exe", None).is_err());
        assert!(made_from("container:fedora", None).unwrap().exec.contains(&"fedora".to_string()));
    }

    #[test]
    fn a_program_double_clicked_becomes_an_app() {
        for end in ["exe", "msi", "appimage"] {
            assert!(is_a_program(end), "{end}");
        }
        assert!(!is_a_program("wav") && !is_a_program(""));
    }

    #[test]
    fn a_flathub_name_is_told_from_a_file() {
        for yes in ["org.audacityteam.Audacity", "org.blender.Blender", "io.github.some_one.App-2"] {
            assert!(is_on_flathub(yes), "{yes}");
        }
        // The last would be taken for an option, not a name.
        for no in ["My Synth.exe", "a.b.exe", "/home/me/org.a.B", "org.a.B.AppImage", "audacity", "org..Audacity", "a.b", "https://a.b.c", "-u.b.c"] {
            assert!(!is_on_flathub(no), "{no}");
        }
    }

    #[test]
    fn being_closed_isnt_a_crash() {
        assert!(crashed(Kind::Linux, false, None) && crashed(Kind::Linux, false, Some(1)));
        assert!(!crashed(Kind::Linux, true, Some(0)) && !crashed(Kind::Linux, false, Some(143)));
        // A container's window ends as the last thing typed in it did.
        assert!(!crashed(Kind::Container, false, Some(1)) && crashed(Kind::Container, false, Some(230)));
    }

    #[test]
    fn a_dollar_in_a_files_name_stays() {
        // systemd-run would fill in ${these} from the settings around it.
        assert!(scope(&App::default(), 1).iter().any(|w| w == "--expand-environment=no"));
    }

    #[test]
    fn flatpaks_get_what_was_allowed_and_nothing_else() {
        let mut a = App { id: "org.x.Y".into(), exec: vec!["org.x.Y".into()], ..Default::default() };
        a.wants.files.insert("Documents".into(), String::new());
        let at = Place { home: "/home/me".into(), app_home: "/a".into(), runtime: "/run/user/1".into(), wayland: String::new(), display: String::new(), dark: true };
        let shut = flatpak(&a, &BTreeSet::new(), &at, &[]).join(" ");
        assert!(shut.contains("--unshare=network") && shut.contains("sound-play-pulse") && !shut.contains("/home/me"));
        let open = flatpak(&a, &["network", "microphone", "files:Documents"].map(String::from).into(), &at, &[]).join(" ");
        assert!(open.contains("--share=network") && open.contains("sound-record-pulse") && open.contains("--filesystem=/home/me/Documents"));
    }
}
