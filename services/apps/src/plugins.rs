//! Plug-ins for the whole system, not one program: each loaded plug-in is a
//! node in the sound graph that anything can be played through. Each is a
//! process of its own, in walls of its own: when one crashes, it goes quiet
//! and nothing else does (as Kalibre's plug-ins apart, its decision 0192).

use crate::app::{App, Kind};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// What Carla can play. (CLAP isn't among them yet; Kalibre plays those itself.)
const FORMATS: [(&str, &str); 3] = [("vst3", "VST3"), ("lv2", "LV2"), ("vst", "VST2")];

fn title(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Every plug-in in the usual folders. Only their names are read here: a
/// plug-in's own code never runs outside its walls.
pub fn scan(home: &Path, system: &Path) -> Vec<Value> {
    let mut found = vec![];
    for (ending, format) in FORMATS {
        let suffix = if ending == "vst" { "so" } else { ending };
        for dir in [home.join(format!(".{ending}")), system.join("lib").join(ending)] {
            walk(&dir, suffix, 3, &mut |p| {
                found.push(json!({"path": p, "name": title(p), "format": format}));
            });
        }
    }
    found.sort_by_key(|v| v["name"].as_str().unwrap_or("").to_lowercase());
    found
}

fn walk(dir: &Path, suffix: &str, deep: u32, found: &mut impl FnMut(&Path)) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x.eq_ignore_ascii_case(suffix)) {
            found(&p);
        } else if deep > 0 && p.is_dir() {
            walk(&p, suffix, deep - 1, found);
        }
    }
}

/// The plug-in as an app, to be started like any other.
pub fn as_app(plugin: &Value) -> Option<App> {
    let path = PathBuf::from(plugin["path"].as_str()?);
    let name = plugin["name"].as_str()?.to_string();
    let format = plugin["format"].as_str()?.to_lowercase();
    let plain: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    Some(App {
        id: format!("plugin.{format}.{plain}"),
        name: name.clone(),
        kind: Kind::Plugin,
        // Carla plays one plug-in as one JACK client: a node in our graph.
        exec: vec!["carla-single".into(), "native".into(), format, path.to_string_lossy().into_owned()],
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_them_in_makers_folders_and_once_each() {
        let root = std::env::temp_dir().join(format!("kos-plugins-{}", std::process::id()));
        std::fs::create_dir_all(root.join(".vst3/FabFilter/Pro-Q 4.vst3/Contents/x.vst3")).unwrap();
        std::fs::create_dir_all(root.join(".clap")).unwrap();
        std::fs::write(root.join(".clap/Surge XT.clap"), "").unwrap();
        std::fs::create_dir_all(root.join(".lv2/Surge XT.lv2")).unwrap();
        let all = scan(&root, Path::new("/nowhere"));
        assert_eq!(all.iter().map(|p| p["name"].as_str().unwrap()).collect::<Vec<_>>(), ["Pro-Q 4", "Surge XT"]);
        let app = as_app(&all[0]).unwrap();
        assert_eq!(app.id, "plugin.vst3.Pro-Q-4");
        assert!(app.check().is_ok());
        std::fs::remove_dir_all(root).unwrap();
    }
}
