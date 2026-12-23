//! What an AI can do here. Each tool is a thin word for something a service
//! already does, so an AI can do nothing a person couldn't, and it all goes
//! through the same walls and the same log.

use kos_bus::{call, run, text, Fault, Result};
use serde_json::{json, Value};
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Needs {
    /// Only looks at what isn't private.
    Nothing,
    /// Changes something, or sees something private: asked about.
    Asking,
}

pub struct Tool {
    pub name: &'static str,
    pub about: &'static str,
    pub needs: Needs,
    /// What the question says it wants to do.
    pub asks: &'static str,
    /// (name, type, about, required)
    pub takes: &'static [(&'static str, &'static str, &'static str, bool)],
}

use Needs::*;
pub const TOOLS: &[Tool] = &[
    Tool { name: "get_system", about: "The build, the kernel, whether it runs from a thumb stick, and what it's busy with. Call it first.", needs: Nothing, asks: "", takes: &[] },
    Tool { name: "get_sound", about: "Every sound device and app in the sound graph with their ports (names to use in connect_sound), what's connected to what, the buffer, the rate, and how many blocks were late.", needs: Nothing, asks: "", takes: &[] },
    Tool { name: "list_apps", about: "The apps installed: id, name, kind, whether running, and the files each opens.", needs: Nothing, asks: "", takes: &[] },
    Tool { name: "list_plugins", about: "The plug-ins that can be loaded into the system's sound.", needs: Nothing, asks: "", takes: &[] },
    Tool { name: "list_folder", about: "A folder in Home: each thing's name, size, and what KalibreOS understands it to be (a drum loop, an invoice).", needs: Nothing, asks: "", takes: &[("folder", "string", "From Home: Music/Samples. Leave out for Home.", false)] },
    Tool { name: "search_files", about: "Finds files by name, kind, tempo, key, person or words inside: “drum loop 96”, “invoice tidewater”.", needs: Nothing, asks: "", takes: &[("words", "string", "What to look for.", true)] },
    Tool { name: "about_file", about: "What a file is and why, the project, people, apps and dates it's tied to, the files it needs, and the files that use it.", needs: Nothing, asks: "", takes: &[("path", "string", "From Home.", true)] },
    Tool { name: "read_file", about: "The words in a text file (up to 64 KB).", needs: Asking, asks: "read a file", takes: &[("path", "string", "From Home.", true)] },
    Tool { name: "write_file", about: "Writes a new text file. Never writes over one that's there.", needs: Asking, asks: "write a new file", takes: &[("path", "string", "From Home.", true), ("text", "string", "What goes in it.", true)] },
    Tool { name: "make_folder", about: "Makes a folder.", needs: Asking, asks: "make a folder", takes: &[("path", "string", "From Home.", true)] },
    Tool { name: "move_file", about: "Moves or renames a file or folder. Never onto one that's there.", needs: Asking, asks: "move a file", takes: &[("from", "string", "From Home.", true), ("to", "string", "From Home, with its name.", true)] },
    Tool { name: "bin_file", about: "Puts a file or folder in the Bin, where the person can get it back.", needs: Asking, asks: "put a file in the Bin", takes: &[("path", "string", "From Home.", true)] },
    Tool { name: "open_app", about: "Opens an app by id, with files if given.", needs: Asking, asks: "open an app", takes: &[("id", "string", "From list_apps, or a plug-in's from list_plugins.", true), ("files", "array", "Paths from Home.", false)] },
    Tool { name: "open_file", about: "Opens a file in the app for it.", needs: Asking, asks: "open a file", takes: &[("path", "string", "From Home.", true)] },
    Tool { name: "close_app", about: "Closes a running app. What isn't saved in it may be lost.", needs: Asking, asks: "close an app", takes: &[("id", "string", "The app's id.", true)] },
    Tool { name: "connect_sound", about: "Connects an output to an input, on the very sample, and keeps it so when either comes back.", needs: Asking, asks: "connect sound", takes: &[("from", "string", "An output port, from get_sound.", true), ("to", "string", "An input port.", true)] },
    Tool { name: "disconnect_sound", about: "Takes a connection out.", needs: Asking, asks: "disconnect sound", takes: &[("from", "string", "An output port.", true), ("to", "string", "An input port.", true)] },
    Tool { name: "set_buffer", about: "The buffer in samples (16 to 1024), or 0 to let KalibreOS keep it as small as it can.", needs: Asking, asks: "change the sound buffer", takes: &[("size", "integer", "16, 32, 64, 128, 256, 512, 1024, or 0.", true)] },
    Tool { name: "set_volume", about: "A device's or app's volume.", needs: Asking, asks: "change a volume", takes: &[("id", "integer", "From get_sound.", true), ("volume", "number", "0 to 1.", true)] },
    Tool { name: "look_at_screen", about: "A picture of the whole screen.", needs: Asking, asks: "look at your screen", takes: &[] },
    Tool { name: "click", about: "Clicks at a place on the screen, from its top left.", needs: Asking, asks: "click on your screen", takes: &[("x", "integer", "Points from the left.", true), ("y", "integer", "Points from the top.", true), ("button", "string", "left (as when left out), right or middle.", false), ("twice", "boolean", "A double-click.", false)] },
    Tool { name: "type_text", about: "Types into the window in front.", needs: Asking, asks: "type into the window in front", takes: &[("text", "string", "What to type.", true)] },
    Tool { name: "press_keys", about: "Presses a key with others held: “ctrl+s”, “Return”.", needs: Asking, asks: "press keys", takes: &[("keys", "string", "Joined with +; the last is pressed, the others held.", true)] },
];

pub fn describe() -> Value {
    json!(TOOLS
        .iter()
        .map(|t| {
            let mut props = serde_json::Map::new();
            for (n, kind, about, _) in t.takes {
                let mut p = json!({"type": kind, "description": about});
                if *kind == "array" {
                    p["items"] = json!({"type": "string"});
                }
                props.insert(n.to_string(), p);
            }
            let must: Vec<&str> = t.takes.iter().filter(|x| x.3).map(|x| x.0).collect();
            json!({"name": t.name, "description": t.about, "inputSchema": {"type": "object", "properties": props, "required": must},
                   "annotations": {"readOnlyHint": t.needs == Nothing, "openWorldHint": false}})
        })
        .collect::<Vec<_>>())
}

/// A path from Home, inside it, and nothing hidden: an AI has no business in
/// keys, settings or KalibreOS's own files.
pub fn in_home(home: &Path, given: &str) -> Result<PathBuf> {
    let p = Path::new(given.trim_start_matches("~/"));
    let p = p.strip_prefix(home).unwrap_or(p);
    let fine = p.components().all(|c| matches!(c, Component::Normal(n) if !n.to_string_lossy().starts_with('.')) || c == Component::CurDir);
    if !fine {
        return Err(Fault(format!("“{given}” isn’t in Home. Give a path from Home, like Music/Song.wav.")));
    }
    // A link inside Home mustn't lead out of it.
    let full = home.join(p);
    let real_home = home.canonicalize()?;
    let mut there = full.as_path();
    while !there.exists() {
        there = there.parent().ok_or("That isn’t in Home.")?;
    }
    let real = there.canonicalize()?;
    let inside = real.strip_prefix(&real_home).map_err(|_| Fault(format!("“{given}” leads out of Home.")))?;
    if inside.components().any(|c| c.as_os_str().to_string_lossy().starts_with('.')) {
        return Err(Fault(format!("“{given}” leads to something hidden.")));
    }
    Ok(full)
}

fn keys(words: &str) -> Vec<String> {
    let all: Vec<&str> = words.split('+').map(str::trim).filter(|w| !w.is_empty()).collect();
    let Some((last, held)) = all.split_last() else { return vec![] };
    let held: Vec<String> = held.iter().map(|h| match h.to_lowercase().as_str() { "super" | "cmd" => "logo".into(), h => h.to_string() }).collect();
    let mut w: Vec<String> = held.iter().flat_map(|h| ["-M".into(), h.clone()]).collect();
    w.extend(["-k".into(), last.to_string()]);
    w.extend(held.iter().flat_map(|h| ["-m".into(), h.clone()]));
    w
}

pub enum Gave {
    Data(Value),
    Picture(Vec<u8>),
}

pub fn use_tool(name: &str, p: &Value, home: &Path) -> Result<Gave> {
    let path = |key: &str| in_home(home, text(p, key)?);
    let s = |p: &Path| p.to_string_lossy().into_owned();
    let data = match name {
        "get_system" => call("system", "about", json!({}))?,
        "get_sound" => call("audio", "state", json!({}))?,
        "list_apps" => call("apps", "list", json!({}))?,
        "list_plugins" => call("apps", "plugins", json!({}))?,
        "list_folder" => {
            let dir = in_home(home, p["folder"].as_str().unwrap_or(""))?;
            let known = call("index", "in_folder", json!({"folder": s(&dir)})).unwrap_or(json!([]));
            let mut all = vec![];
            for e in std::fs::read_dir(&dir)?.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') {
                    continue;
                }
                let k = known.as_array().into_iter().flatten().find(|k| k["name"] == json!(name));
                let folder = e.path().is_dir();
                all.push(json!({"name": name, "folder": folder, "size": e.metadata().ok().filter(|_| !folder).map(|m| m.len()),
                                "kind": k.map(|k| &k["kind"]), "facts": k.map(|k| &k["facts"])}));
            }
            all.sort_by_key(|a| a["name"].as_str().unwrap_or("").to_lowercase());
            json!(all)
        }
        "search_files" => call("index", "search", json!({"words": text(p, "words")?}))?,
        "about_file" => call("index", "about", json!({"path": s(&path("path")?)}))?,
        "read_file" => {
            use std::io::Read;
            let mut b = vec![];
            std::fs::File::open(path("path")?)?.take(65536).read_to_end(&mut b)?;
            if b.contains(&0) {
                return Err("That isn’t a text file. about_file says what it is.".into());
            }
            json!(String::from_utf8_lossy(&b))
        }
        "write_file" => {
            use std::io::Write;
            let f = path("path")?;
            let mut f = std::fs::File::create_new(&f).map_err(|e| Fault(format!("It couldn’t be written: {e}. Choose another name.")))?;
            f.write_all(p["text"].as_str().unwrap_or("").as_bytes())?;
            json!("Written.")
        }
        "make_folder" => {
            std::fs::create_dir_all(path("path")?)?;
            json!("Made.")
        }
        "move_file" => {
            let (from, to) = (path("from")?, path("to")?);
            if to.exists() {
                return Err("There’s already something there with that name. Choose another.".into());
            }
            std::fs::rename(from, to)?;
            json!("Moved.")
        }
        "bin_file" => {
            let f = path("path")?;
            if f == home {
                return Err("Home itself can’t go in the Bin.".into());
            }
            run("gio", &["trash", &s(&f)])?;
            json!("It’s in the Bin.")
        }
        "open_app" => {
            let files = p["files"].as_array().into_iter().flatten().filter_map(|f| f.as_str()).map(|f| in_home(home, f).map(|f| s(&f))).collect::<Result<Vec<_>>>()?;
            call("apps", "open", json!({"id": text(p, "id")?, "files": files}))?
        }
        "open_file" => call("apps", "open_file", json!({"path": s(&path("path")?)}))?,
        "close_app" => {
            let id = text(p, "id")?;
            let all = call("apps", "running", json!({}))?;
            let runs: Vec<&Value> = all.as_array().into_iter().flatten().filter(|r| r["app"] == json!(id)).collect();
            if runs.is_empty() {
                return Err("That app isn’t running.".into());
            }
            for r in runs {
                call("apps", "close", json!({"run": r["run"]}))?;
            }
            json!("Closed.")
        }
        "connect_sound" => call("audio", "connect", p.clone())?,
        "disconnect_sound" => call("audio", "disconnect", p.clone())?,
        "set_buffer" => {
            let size = p["size"].as_u64().unwrap_or(0);
            call("audio", "set_buffer", if size == 0 { json!({"auto": true}) } else { json!({"size": size}) })?
        }
        "set_volume" => call("audio", "set_volume", p.clone())?,
        "look_at_screen" => {
            let out = std::process::Command::new("grim").args(["-t", "jpeg", "-q", "80", "-"]).output()?;
            if !out.status.success() {
                return Err("The screen couldn’t be seen.".into());
            }
            return Ok(Gave::Picture(out.stdout));
        }
        "click" => {
            let at = |k: &str| p[k].as_i64().map(|v| v.clamp(0, 16384).to_string()).ok_or_else(|| Fault(format!("“{k}” is missing.")));
            let (x, y) = (at("x")?, at("y")?);
            let button = match p["button"].as_str().unwrap_or("left") {
                b @ ("left" | "right" | "middle") => b,
                _ => return Err("A button is left, right or middle.".into()),
            };
            // It only knows how to move from where it is: to the corner first.
            run("wlrctl", &["pointer", "move", "-20000", "-20000"])?;
            run("wlrctl", &["pointer", "move", &x, &y])?;
            for _ in 0..if p["twice"] == json!(true) { 2 } else { 1 } {
                run("wlrctl", &["pointer", "click", button])?;
            }
            json!("Clicked.")
        }
        "type_text" => {
            run("wtype", &["--", text(p, "text")?])?;
            json!("Typed.")
        }
        "press_keys" => {
            let k = keys(text(p, "keys")?);
            run("wtype", &k.iter().map(|s| s.as_str()).collect::<Vec<_>>())?;
            json!("Pressed.")
        }
        _ => return Err(Fault(format!("There’s no tool called “{name}”."))),
    };
    Ok(Gave::Data(data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ai_stays_in_home() {
        let home = std::env::temp_dir().join(format!("kos-mcp-{}", std::process::id()));
        std::fs::create_dir_all(home.join("Music")).unwrap();
        std::fs::create_dir_all(home.join(".ssh")).unwrap();
        let _ = std::os::unix::fs::symlink("/etc", home.join("way-out"));
        let _ = std::os::unix::fs::symlink(home.join(".ssh"), home.join("keys"));
        assert_eq!(in_home(&home, "Music/new.txt").unwrap(), home.join("Music/new.txt"));
        assert_eq!(in_home(&home, &format!("{}/Music", home.display())).unwrap(), home.join("Music"));
        assert!(in_home(&home, "").is_ok());
        for bad in ["../x", "/etc/passwd", ".ssh/id", "Music/../../x", "way-out/passwd", "keys/id", "Music/.x"] {
            assert!(in_home(&home, bad).is_err(), "{bad}");
        }
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn whatever_changes_or_is_private_asks() {
        for t in TOOLS {
            let looks = ["get_", "list_", "search_", "about_"].iter().any(|p| t.name.starts_with(p));
            assert_eq!(t.needs == Nothing, looks, "{}", t.name);
            assert_eq!(t.needs == Asking, !t.asks.is_empty(), "{}", t.name);
        }
        assert_eq!(keys("ctrl+shift+s"), ["-M", "ctrl", "-M", "shift", "-k", "s", "-m", "ctrl", "-m", "shift"]);
    }
}
