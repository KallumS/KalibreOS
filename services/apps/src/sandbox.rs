//! The walls round an app. It starts with nothing, and is handed only what it
//! was allowed: this file is the whole of what an app can reach.
//!
//! Made with bubblewrap: the app gets a computer of its own with no files,
//! no network, no devices and no other programs in it, then the pieces below.
//! None of KalibreOS's own sockets are ever among them.

use crate::app::{App, Kind};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub struct Place {
    pub home: PathBuf,      // the person's
    pub app_home: PathBuf,  // the app's own, which it sees as Home
    pub runtime: PathBuf,   // XDG_RUNTIME_DIR
    pub wayland: String,    // the display's socket, by name
    pub display: String,    // X11's, for apps that need it
    pub dark: bool,         // the theme's
}

/// Whether the theme chosen in Settings is dark: the look says. One kept before
/// it did is dark in all but the fifth (4).
pub fn dark(look: Option<serde_json::Value>) -> bool {
    let Some(look) = look else { return true };
    !look["light"].as_bool().unwrap_or(look["theme"].as_i64() == Some(4))
}

/// Read-only parts of the system an app needs to start at all.
const SYSTEM: [&str; 6] = ["/nix/store", "/run/current-system/sw", "/run/opengl-driver", "/usr", "/bin", "/lib64"];
/// Settings that say nothing about the person.
const ETC: [&str; 9] = [
    "/etc/fonts", "/etc/ssl", "/etc/static", "/etc/localtime", "/etc/zoneinfo", "/etc/alsa", "/etc/pipewire",
    "/etc/profiles", "/etc/ld.so.cache",
];
const NETWORK: [&str; 3] = ["/etc/resolv.conf", "/etc/hosts", "/etc/nsswitch.conf"];
/// What an app is told of the person's settings.
/// (LD_LIBRARY_PATH is only where PipeWire's own JACK is: see services.nix.)
const TOLD: [&str; 7] = ["PATH", "LD_LIBRARY_PATH", "LANG", "LC_ALL", "TZ", "XDG_DATA_DIRS", "XCURSOR_SIZE"];

/// bubblewrap's words for this app, with these permissions, opening these files.
pub fn walls(app: &App, allowed: &BTreeSet<String>, files: &[PathBuf], at: &Place, env: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let mut a: Vec<String> = vec![];
    let mut add = |words: &[&str]| a.extend(words.iter().map(|w| w.to_string()));
    let s = |p: &Path| p.to_string_lossy().into_owned();
    let has = |p: &str| allowed.contains(p);

    // Nothing. (--new-session: it can't type into the terminal that started it.)
    add(&["--unshare-all", "--die-with-parent", "--new-session", "--clearenv", "--hostname", "kalibre"]);
    add(&["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp", "--tmpfs", "/run", "--dir", "/var"]);
    for p in SYSTEM.iter().chain(&ETC) {
        add(&["--ro-bind-try", p, p]);
    }

    // Itself: a Home of its own, and its own corner for sockets.
    let (home, run) = (s(&at.home), s(&at.runtime));
    add(&["--bind", &s(&at.app_home), &home, "--perms", "0700", "--dir", &run]);
    add(&["--chdir", &home, "--setenv", "HOME", &home, "--setenv", "XDG_RUNTIME_DIR", &run]);
    for key in TOLD {
        if let Some(v) = env(key) {
            add(&["--setenv", key, &v]);
        }
    }
    add(&["--setenv", "KALIBREOS", "1"]);
    if at.dark {
        add(&["--setenv", "ADW_DEBUG_COLOR_SCHEME", "prefer-dark"]);
    }

    // A window, and the graphics card to draw it with.
    let socket = |name: &str| s(&at.runtime.join(name));
    if !at.wayland.is_empty() {
        // The kos-window socket is one the desktop knows is an app's: through
        // it nobody can look at the screen or type into another app.
        add(&["--ro-bind-try", &socket("kalibre/window"), &socket("wayland-0"), "--setenv", "WAYLAND_DISPLAY", "wayland-0"]);
    }
    // Whoever's on X11 can watch every other window there, and its keys.
    if let Some(n) = at.display.strip_prefix(':').and_then(|d| d.split('.').next()).filter(|_| app.on_x11()) {
        let x = format!("/tmp/.X11-unix/X{n}");
        add(&["--ro-bind-try", &x, &x, "--setenv", "DISPLAY", &at.display]);
    }
    for p in ["/dev/dri", "/dev/nvidia0", "/dev/nvidiactl", "/dev/nvidia-modeset", "/dev/nvidia-uvm"] {
        add(&["--dev-bind-try", p, p]);
    }
    for p in ["/sys/dev/char", "/sys/devices/pci0000:00", "/sys/bus/pci", "/sys/devices/system/cpu"] {
        add(&["--ro-bind-try", p, p]);
    }

    // Sound: always to be heard, only to listen when allowed. PipeWire knows
    // which of the two it is by the socket it comes in on.
    let sound = if has("microphone") { "kalibre/sound-record" } else { "kalibre/sound-play" };
    add(&["--ro-bind-try", &socket(sound), &socket("pipewire-0")]);
    add(&["--ro-bind-try", &socket(&format!("{sound}-pulse")), &socket("pulse/native")]);
    if app.wants.midi {
        add(&["--dev-bind-try", "/dev/snd/seq", "/dev/snd/seq"]);
    }

    if has("network") {
        add(&["--share-net"]);
        for p in NETWORK {
            add(&["--ro-bind-try", p, p]);
        }
    }
    if has("camera") {
        for n in 0..8 {
            let v = format!("/dev/video{n}");
            add(&["--dev-bind-try", &v, &v]);
        }
    }
    for place in app.wants.files.keys().filter(|p| has(&format!("files:{p}"))) {
        let p = s(&at.home.join(place));
        add(&["--bind-try", &p, &p]);
    }
    // A file the person opened in it is theirs to give: that file, not its folder.
    for f in files {
        let f = s(f);
        add(&["--bind-try", &f, &f]);
    }
    if app.kind == Kind::Plugin || app.wants.plugins {
        // The plug-ins, to read: one's own files may be anywhere among them.
        for p in [".vst3", ".clap", ".lv2", ".vst"] {
            let p = s(&at.home.join(p));
            add(&["--ro-bind-try", &p, &p]);
        }
        // They're made for other Linuxes, and look for libraries by name (apps.nix has the usual ones).
        let ours = env("LD_LIBRARY_PATH").map(|v| v + ":").unwrap_or_default();
        add(&["--setenv", "LD_LIBRARY_PATH", &format!("{ours}/run/current-system/sw/share/nix-ld/lib")]);
    }
    if app.kind == Kind::Windows {
        // The program (or its installer) where it was put: that file alone.
        add(&["--ro-bind-try", &app.exec[0], &app.exec[0]]);
        add(&["--setenv", "WINEPREFIX", &format!("{home}/.wine"), "--setenv", "WINEDEBUG", "-all"]);
    }
    a.push("--".into());
    a.extend(command(app, &home, at.dark));
    a.extend(files.iter().map(|f| s(f)));
    a
}

/// What is run inside.
fn command(app: &App, home: &str, dark: bool) -> Vec<String> {
    let first = app.exec[0].clone();
    let mut words = match app.kind {
        // kos-wine sets Windows up the first time, with ASIO onto our sound.
        Kind::Windows => ["kos-wine".to_string()].into_iter().chain(app.exec.clone()).collect(),
        // Chromium's own sandbox is inside ours.
        Kind::Web => vec![
            "chromium".into(),
            format!("--app={first}"),
            format!("--user-data-dir={home}/.web"),
            "--ozone-platform-hint=auto".into(),
            "--no-first-run".into(),
        ],
        _ => app.exec.clone(),
    };
    if dark && words[0] == "chromium" {
        words.insert(1, "--force-dark-mode".into());
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn place(name: &str) -> Place {
        let root = std::env::temp_dir().join(format!("kos-walls-{name}-{}", std::process::id()));
        for d in ["home/Music", "home/.ssh", "app", "run/kalibre"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(root.join("home/.ssh/key"), "secret").unwrap();
        std::fs::write(root.join("home/Music/song.wav"), "la").unwrap();
        std::fs::write(root.join("home/letter.txt"), "dear").unwrap();
        std::fs::write(root.join("run/kalibre/permit.sock"), "").unwrap();
        Place {
            home: root.join("home"),
            app_home: root.join("app"),
            runtime: root.join("run"),
            wayland: "wayland-9".into(),
            display: String::new(),
            dark: true,
        }
    }
    fn app(script: &str) -> App {
        let mut a = App { id: "t".into(), name: "T".into(), exec: vec!["sh".into(), "-c".into(), script.into()], ..Default::default() };
        a.wants.files.insert("Music".into(), "songs".into());
        a
    }
    /// Really runs it, and gives what it printed.
    fn inside(at: &Place, script: &str, allowed: &[&str], files: &[PathBuf]) -> String {
        let allowed = allowed.iter().map(|s| s.to_string()).collect();
        let mut words = walls(&app(script), &allowed, files, at, &|k| std::env::var(k).ok());
        // This computer isn't KalibreOS: its programs are in the usual places.
        words.splice(0..0, ["--ro-bind-try", "/lib", "/lib"].map(String::from));
        let out = Command::new("bwrap").args(&words).output().expect("bubblewrap is needed for this test");
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().into()
    }

    #[test]
    fn an_app_sees_nothing_it_wasnt_given() {
        let at = place("nothing");
        let home = at.home.to_string_lossy().into_owned();
        assert_eq!(inside(&at, "ls -A $HOME | wc -l; ls $XDG_RUNTIME_DIR | wc -l", &[], &[]), "0\n0");
        assert_eq!(inside(&at, &format!("cat {home}/.ssh/key 2>/dev/null || echo no"), &[], &[]), "no");
        // Only itself among the programs running, only its own network.
        assert_eq!(inside(&at, "ls /proc | grep -c '^[0-9]'", &[], &[]).parse::<u32>().unwrap() < 6, true);
        assert_eq!(inside(&at, "grep -vc 'lo:' /proc/net/dev", &[], &[]), "2", "only the headings");
        assert_eq!(inside(&at, "ls /dev/snd /dev/video0 2>/dev/null | wc -l", &[], &[]), "0");
        // The system can be read, not written.
        assert_eq!(inside(&at, "touch /usr/x 2>/dev/null || echo no", &[], &[]), "no");
    }

    #[test]
    fn what_was_allowed_is_there_and_no_more() {
        let at = place("allowed");
        let song = at.home.join("Music/song.wav");
        assert_eq!(inside(&at, "ls -A $HOME; cat $HOME/Music/song.wav; echo; ls -A $HOME/.ssh 2>/dev/null | wc -l", &["files:Music"], &[]), "Music\nla\n0");
        // A folder it never said it wanted stays shut, whatever the grant says.
        assert_eq!(inside(&at, "ls -A $HOME/Music $HOME/.ssh 2>/dev/null | grep -v : ; true", &["files:.ssh"], &[]), "");
        // One file opened in it: that file, not those beside it.
        std::fs::write(at.home.join("Music/other.wav"), "x").unwrap();
        assert_eq!(inside(&at, "ls $HOME/Music", &[], &[song]), "song.wav");
        // What it writes in its Home stays in its own.
        inside(&at, "echo hi > $HOME/kept", &[], &[]);
        assert!(at.app_home.join("kept").exists() && !at.home.join("kept").exists());
    }

    #[test]
    fn an_app_that_plays_plug_ins_can_read_them() {
        let at = place("plugins");
        // As KalibreOS makes them: a folder that's seen, and the name plug-in makers look for.
        std::fs::create_dir_all(at.home.join("Plug-ins/VST3/Tape.vst3")).unwrap();
        std::os::unix::fs::symlink("Plug-ins/VST3", at.home.join(".vst3")).unwrap();
        let say = |plugins: bool, script: &str| {
            let mut a = app(script);
            a.wants.plugins = plugins;
            let mut words = walls(&a, &BTreeSet::new(), &[], &at, &|k| std::env::var(k).ok());
            words.splice(0..0, ["--ro-bind-try", "/lib", "/lib"].map(String::from));
            String::from_utf8_lossy(&Command::new("bwrap").args(&words).output().unwrap().stdout).trim().to_string()
        };
        assert_eq!(say(false, "ls $HOME/.vst3 2>/dev/null"), "");
        assert_eq!(say(true, "ls $HOME/.vst3; touch $HOME/.vst3/x 2>/dev/null || echo only to read"), "Tape.vst3\nonly to read");
        let kalibre: App = toml::from_str(include_str!("../../../apps/kalibre.toml")).unwrap();
        assert!(kalibre.wants.plugins);
    }

    #[test]
    fn apps_are_dark_when_the_desk_is() {
        let mut at = place("dark");
        let web = App { exec: vec!["https://example.com".into()], kind: Kind::Web, ..app("x") };
        let say = |at: &Place, a: &App| walls(a, &BTreeSet::new(), &[], at, &|_| None).join(" ");
        assert!(say(&at, &app("x")).contains("ADW_DEBUG_COLOR_SCHEME prefer-dark"));
        assert!(say(&at, &web).contains("chromium --force-dark-mode --app=https://example.com"));
        at.dark = false;
        assert!(!say(&at, &app("x")).contains("COLOR_SCHEME") && !say(&at, &web).contains("--force-dark-mode"));
        assert!(dark(None) && dark(Some(serde_json::json!({ "theme": 0 }))) && !dark(Some(serde_json::json!({ "theme": 4 }))));
        // Any theme may be light, the musician's own too.
        assert!(!dark(Some(serde_json::json!({ "theme": 19, "light": true }))) && dark(Some(serde_json::json!({ "theme": 4, "light": false }))));
    }

    /// Programs on X11 can see each other's windows and keys: the door to it is only for those
    /// that can't draw a window without.
    #[test]
    fn only_an_app_that_needs_x11_gets_it() {
        let mut at = place("x11");
        at.display = ":0".into();
        let has = |a: &App| walls(a, &BTreeSet::new(), &[], &at, &|_| None).join(" ").contains("X11");
        let of = |kind: Kind| App { kind, ..app("x") };
        assert!(!has(&of(Kind::Native)) && !has(&App { exec: vec!["https://example.com".into()], ..of(Kind::Web) }));
        assert!(has(&of(Kind::Windows)) && has(&of(Kind::Linux)) && has(&of(Kind::Plugin)));
        for (file, needs) in [
            (include_str!("../../../apps/kalibre.toml"), true),
            (include_str!("../../../apps/browser.toml"), false),
            (include_str!("../../../apps/player.toml"), false),
            (include_str!("../../../apps/writer.toml"), false),
        ] {
            let a: App = toml::from_str(file).unwrap();
            assert_eq!(has(&a), needs, "{}", a.name);
        }
    }

    #[test]
    fn the_microphone_is_another_socket() {
        let at = place("mic");
        let with = |p: &[&str]| walls(&app("x"), &p.iter().map(|s| s.to_string()).collect(), &[], &at, &|_| None).join(" ");
        assert!(with(&[]).contains("sound-play") && !with(&[]).contains("sound-record"));
        assert!(with(&["microphone"]).contains("sound-record") && !with(&["microphone"]).contains("sound-play"));
        assert!(!with(&[]).contains("--share-net") && with(&["network"]).contains("--share-net"));
        assert!(!with(&["microphone", "network", "camera"]).contains(".sock"), "our own sockets are never handed over");
    }
}
