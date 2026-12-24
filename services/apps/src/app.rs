//! What an app is: a small text file saying how to start it and what it would
//! like. Wanting isn't having: every want is asked about first (kos-permit).

use kos_bus::{Fault, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Native,
    Linux,
    Flatpak,
    Windows,
    Web,
    Container,
    Plugin,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct App {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub kind: Kind,
    /// The program and its words. For Windows, the .exe; for the web, the address.
    pub exec: Vec<String>,
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub icon: String,
    /// File endings it opens: "wav", "kalibre".
    #[serde(default)]
    pub opens: Vec<String>,
    /// In the menu bar from the start.
    #[serde(default)]
    pub in_bar: bool,
    #[serde(default)]
    pub wants: Wants,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Wants {
    /// Each with the reason shown when it's asked for.
    pub microphone: Option<String>,
    pub camera: Option<String>,
    pub network: Option<String>,
    /// MIDI devices: not asked about, but only for apps that say so.
    #[serde(default)]
    pub midi: bool,
    /// The plug-in folders, to read: not asked about either, for a DAW.
    #[serde(default)]
    pub plugins: bool,
    /// Its window is an X11 one: only for a program that has no Wayland (0007).
    #[serde(default)]
    pub x11: bool,
    /// Folders in Home, by name: files.Music = "Your songs are kept there."
    #[serde(default)]
    pub files: BTreeMap<String, String>,
}

impl App {
    /// Whether it's let onto X11. Windows programs and plug-ins' windows are always there, and a
    /// Linux program someone adds may be: nothing in it says.
    pub fn on_x11(&self) -> bool {
        self.wants.x11 || matches!(self.kind, Kind::Windows | Kind::Linux | Kind::Plugin)
    }

    /// The permissions it asks for: (name, reason).
    pub fn asks(&self) -> Vec<(String, String)> {
        let w = &self.wants;
        let mut out = vec![];
        for (name, why) in [("microphone", &w.microphone), ("camera", &w.camera), ("network", &w.network)] {
            if let Some(why) = why {
                out.push((name.to_string(), why.clone()));
            }
        }
        out.extend(w.files.iter().map(|(place, why)| (format!("files:{place}"), why.clone())));
        out
    }

    pub fn check(&self) -> Result<()> {
        let plain = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c));
        if !plain(&self.id) || self.id.starts_with('.') || self.id.contains("..") {
            return Err(Fault(format!("“{}” can’t be an app’s id: letters, numbers, dots, dashes only.", self.id)));
        }
        if self.exec.is_empty() {
            return Err(Fault(format!("{} doesn’t say what to run.", self.name)));
        }
        if let Some(bad) = self.wants.files.keys().find(|p| !place_ok(p)) {
            return Err(Fault(format!("{} asks for a folder that isn’t in Home: “{bad}”.", self.name)));
        }
        Ok(())
    }
}

/// A folder inside Home, and not one that holds KalibreOS's own settings or keys.
pub fn place_ok(place: &str) -> bool {
    let p = Path::new(place);
    !place.is_empty()
        && p.components().all(|c| matches!(c, std::path::Component::Normal(n) if !n.to_string_lossy().starts_with('.')))
}

pub fn load(dirs: &[PathBuf]) -> Vec<App> {
    let mut found: BTreeMap<String, App> = BTreeMap::new();
    for dir in dirs {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = e.path();
            if path.extension().is_none_or(|x| x != "toml") {
                continue;
            }
            let app = std::fs::read_to_string(&path)
                .map_err(Fault::from)
                .and_then(|t| toml::from_str::<App>(&t).map_err(|e| Fault(e.message().into())))
                .and_then(|a| a.check().map(|_| a));
            match app {
                // The system's own come first: an app added later can't take their name.
                Ok(a) => {
                    found.entry(a.id.clone()).or_insert(a);
                }
                Err(e) => eprintln!("kos-apps: {} left out: {e}", path.display()),
            }
        }
    }
    let mut all: Vec<App> = found.into_values().collect();
    all.sort_by_key(|a| a.name.to_lowercase());
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_cant_ask_its_way_out_of_home() {
        for bad in ["..", "../etc", "/etc", ".ssh", "Music/../.ssh", "", "Music/.hidden"] {
            assert!(!place_ok(bad), "{bad}");
        }
        assert!(place_ok("Music") && place_ok("Music/Samples"));
        let a = |id: &str| App { id: id.into(), name: "x".into(), exec: vec!["x".into()], ..Default::default() };
        assert!(a("org.kalibre.Kalibre").check().is_ok());
        for bad in ["../x", "a/b", "", ".x", "a..b"] {
            assert!(a(bad).check().is_err(), "{bad}");
        }
    }

    #[test]
    fn every_app_that_ships_reads() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps");
        let files = std::fs::read_dir(&dir).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "toml")).count();
        assert!(files > 0);
        assert_eq!(load(&[dir]).len(), files);
    }
}
