//! Opening files nobody has vouched for.
//!
//! What decodes sound, pictures, films and papers is big and old, and a file
//! made with bad intent can take it over. So it runs in walls with only that
//! one file, to read: no network, no other files, and a time limit. Taken
//! over or crashed, there's nothing there to have.

use kos_bus::{Fault, Result};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const SOUNDS: &[&str] = &[
    "wav", "aif", "aiff", "aifc", "flac", "mp3", "ogg", "oga", "opus", "m4a", "aac", "alac", "wma", "w64", "rf64", "caf", "au", "snd", "ape", "wv",
    "mpc", "tta", "dsf", "dff", "ac3", "dts", "amr", "mka", "weba", "bwf", "sd2", "rx2",
];
pub const FILMS: &[&str] = &[
    "mp4", "mov", "m4v", "mkv", "webm", "avi", "mpg", "mpeg", "wmv", "flv", "mts", "m2ts", "ts", "3gp", "ogv", "mxf", "vob", "dv", "hevc", "y4m",
];
pub const PICTURES: &[&str] = &[
    "png", "jpg", "jpeg", "jfif", "gif", "webp", "bmp", "tif", "tiff", "svg", "heic", "heif", "avif", "jxl", "ico", "psd", "xcf", "exr", "hdr", "tga",
    "ppm", "pgm", "pbm", "jp2", "cr2", "cr3", "nef", "arw", "dng", "raf", "orf", "rw2", "icns",
];
pub const TEXTS: &[&str] = &[
    "txt", "md", "json", "xml", "csv", "toml", "yaml", "yml", "ini", "conf", "log", "lua", "py", "js", "ts", "html", "css", "c", "h", "cpp", "hpp", "mm",
    "rs", "go", "sh", "nix", "jsfx", "qml", "cue", "m3u", "srt", "lrc", "abc", "scl", "sfz",
];
pub const PAPERS: &[&str] = &["pdf", "odt", "doc", "docx", "rtf", "epub", "ps"];

pub fn family(ending: &str) -> &'static str {
    match ending {
        "mid" | "midi" | "kar" => "midi",
        e if crate::tie::project_kind(e).is_some() => "project",
        e if SOUNDS.contains(&e) => "sound",
        // .ts is code more often than film on a computer like this; .mts is film.
        e if TEXTS.contains(&e) => "text",
        e if FILMS.contains(&e) => "film",
        e if PICTURES.contains(&e) => "picture",
        e if PAPERS.contains(&e) => "paper",
        "zip" | "7z" | "rar" | "gz" | "xz" | "zst" | "tar" => "archive",
        "exe" | "msi" | "appimage" => "program",
        "ttf" | "otf" | "woff" | "woff2" => "font",
        _ => "other",
    }
}

/// Runs a decoder on one file, inside. It finds the file at /in and may
/// write to /out, which is `out`.
pub fn within(program: &str, args: &[&str], file: &Path, out: Option<&Path>) -> Result<Vec<u8>> {
    within_secs(120, program, args, file, out)
}

fn within_secs(secs: u32, program: &str, args: &[&str], file: &Path, out: Option<&Path>) -> Result<Vec<u8>> {
    let mut c = Command::new("timeout");
    c.args([&secs.to_string(), "bwrap", "--unshare-all", "--die-with-parent", "--new-session", "--clearenv", "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]);
    for p in ["/nix/store", "/run/current-system/sw", "/usr", "/bin", "/lib", "/lib64", "/etc/fonts", "/etc/ImageMagick-7"] {
        c.args(["--ro-bind-try", p, p]);
    }
    c.args(["--setenv", "PATH", &std::env::var("PATH").unwrap_or_default(), "--setenv", "HOME", "/tmp"]);
    c.arg("--ro-bind").arg(file).arg("/in");
    if let Some(o) = out {
        c.arg("--bind").arg(o).arg("/out");
    }
    c.arg("--").arg(program).args(args).stdin(Stdio::null());
    let done = c.output().map_err(|e| Fault(format!("Couldn’t open it: {e}.")))?;
    if done.status.code() == Some(124) {
        return Err(Fault("It took too long to open. If the computer is busy, close this and open it again in a moment.".into()));
    }
    if !done.status.success() {
        let why = String::from_utf8_lossy(&done.stderr);
        return Err(Fault(format!("{program} couldn’t read it: {}", why.trim().lines().last().unwrap_or("no reason given"))));
    }
    Ok(done.stdout)
}

/// Its sound, mono, for listening to: the first `secs`.
pub fn samples(file: &Path, rate: usize, secs: u32) -> Result<Vec<f32>> {
    let raw = within(
        "ffmpeg",
        &["-v", "error", "-t", &secs.to_string(), "-i", "/in", "-vn", "-ac", "1", "-ar", &rate.to_string(), "-f", "f32le", "-"],
        file,
        None,
    )?;
    Ok(raw.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect())
}

/// What the file says about itself: length, size, tags.
pub fn facts(file: &Path) -> Result<Value> {
    let raw = within("ffprobe", &["-v", "error", "-of", "json", "-show_format", "-show_streams", "/in"], file, None)?;
    let v: Value = serde_json::from_slice(&raw)?;
    let mut f = json!({});
    if let Some(d) = v["format"]["duration"].as_str().and_then(|d| d.parse::<f64>().ok()) {
        f["seconds"] = json!(d);
    }
    let streams = v["streams"].as_array().cloned().unwrap_or_default();
    if let Some(s) = streams.iter().find(|s| s["codec_type"] == "video" && s["disposition"]["attached_pic"] != 1) {
        f["width"] = s["width"].clone();
        f["height"] = s["height"].clone();
    }
    if let Some(s) = streams.iter().find(|s| s["codec_type"] == "audio") {
        f["rate"] = json!(s["sample_rate"].as_str().and_then(|r| r.parse::<u32>().ok()));
        f["channels"] = s["channels"].clone();
        let bits = s["bits_per_raw_sample"].as_str().and_then(|b| b.parse::<u32>().ok()).or(s["bits_per_sample"].as_u64().map(|b| b as u32)).filter(|b| *b > 0);
        f["bits"] = json!(bits);
    }
    let mut tags = serde_json::Map::new();
    for t in std::iter::once(&v["format"]["tags"]).chain(streams.iter().map(|s| &s["tags"])) {
        for (k, x) in t.as_object().into_iter().flatten() {
            tags.entry(k.to_lowercase()).or_insert(x.clone());
        }
    }
    f["tags"] = json!(tags);
    Ok(f)
}

pub fn paper_text(file: &Path, ending: &str) -> String {
    let raw = match ending {
        "pdf" => within("pdftotext", &["-l", "5", "-layout", "/in", "-"], file, None),
        _ => return String::new(),
    };
    raw.map(|r| String::from_utf8_lossy(&r).into_owned()).unwrap_or_default()
}

/// Peaks for a waveform: `n` of (lowest, highest).
pub fn peaks(x: &[f32], n: usize) -> Vec<[f32; 2]> {
    let step = (x.len() as f64 / n as f64).max(1.0);
    (0..n.min(x.len()))
        .map(|i| {
            let part = &x[(i as f64 * step) as usize..(((i + 1) as f64 * step) as usize).min(x.len())];
            let r = |v: f32| (v * 1000.0).round() / 1000.0;
            [r(part.iter().copied().fold(0.0, f32::min)), r(part.iter().copied().fold(0.0, f32::max))]
        })
        .collect()
}

/// What the Explorer shows in the file's place.
pub fn preview(file: &Path, cache: &Path) -> Result<Value> {
    let ending = file.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let about = std::fs::metadata(file)?;
    if about.is_dir() {
        return Err("A folder is opened, not viewed.".into());
    }
    // Made once for each version of a file.
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (file, about.len(), about.modified().ok()).hash(&mut h);
    let dir = cache.join(format!("{:016x}", h.finish()));
    let made = dir.join("view.json");
    if let Some(v) = kos_bus::read_json(&made) {
        return Ok(v);
    }
    std::fs::create_dir_all(&dir)?;
    let v = match family(&ending) {
        "sound" => {
            let x = samples(file, 8000, 3600)?;
            json!({"as": "sound", "peaks": peaks(&x, 1200), "seconds": x.len() as f64 / 8000.0, "facts": facts(file).unwrap_or(json!({}))})
        }
        "film" => {
            within("ffmpeg", &["-v", "error", "-ss", "1", "-i", "/in", "-frames:v", "1", "-vf", "scale='min(1280,iw)':-2", "-y", "/out/poster.jpg"], file, Some(&dir))
                .or_else(|_| within("ffmpeg", &["-v", "error", "-i", "/in", "-frames:v", "1", "-y", "/out/poster.jpg"], file, Some(&dir)))?;
            json!({"as": "film", "poster": dir.join("poster.jpg"), "facts": facts(file).unwrap_or(json!({}))})
        }
        "picture" => {
            // Always redrawn as a PNG inside the walls, so the Explorer itself
            // only ever opens pictures we made.
            let moving = ending == "gif";
            let from = if ["svg", "cr2", "cr3", "nef", "arw", "dng", "raf", "orf", "rw2", "ico", "icns", "psd"].contains(&ending.as_str()) {
                format!("{ending}:/in[0]")
            } else {
                "/in[0]".into()
            };
            let limits = ["-limit", "memory", "1GiB", "-limit", "disk", "2GiB"];
            let mut args: Vec<&str> = vec![&from, "-auto-orient", "-thumbnail", "2000x2000>", "/out/picture.png"];
            args.splice(0..0, limits);
            within("magick", &args, file, Some(&dir))
                .or_else(|_| within("ffmpeg", &["-v", "error", "-i", "/in", "-frames:v", "1", "-y", "/out/picture.png"], file, Some(&dir)))?;
            json!({"as": "picture", "picture": dir.join("picture.png"), "moving": moving, "facts": facts(file).unwrap_or(json!({}))})
        }
        "paper" if ending == "pdf" => {
            within("pdftoppm", &["-l", "12", "-r", "110", "-png", "/in", "/out/page"], file, Some(&dir))?;
            let mut pages: Vec<PathBuf> = std::fs::read_dir(&dir)?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "png")).collect();
            pages.sort();
            json!({"as": "pages", "pages": pages})
        }
        "midi" => {
            let mut v = crate::midi::notes(&std::fs::read(file)?).ok_or("This MIDI file is damaged, or not a MIDI file.")?;
            v["as"] = json!("midi");
            v
        }
        "text" | "project" if about.len() < 32 * 1024 * 1024 => {
            let raw = std::fs::read(file)?;
            if ending == "kalibre" { song(&raw) } else { None }.unwrap_or_else(|| json!({"as": "text", "text": String::from_utf8_lossy(&raw[..raw.len().min(65536)])}))
        }
        _ => json!({"as": "none", "why": format!("KalibreOS can’t show .{ending} files yet. Open it to see what’s in it.")}),
    };
    kos_bus::write_whole(&made, v.to_string().as_bytes())?;
    Ok(v)
}

/// A Kalibre song, by its tracks.
fn song(raw: &[u8]) -> Option<Value> {
    let v: Value = serde_json::from_slice(raw).ok()?;
    v.get("kalibre")?;
    let tracks: Vec<Value> = v["tracks"].as_array()?.iter().take(200).map(|t| json!({"name": t["name"], "kind": t["kind"]})).collect();
    Some(json!({"as": "song", "name": v["name"], "tracks": tracks}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_when_its_time_ran_out() {
        let e = within_secs(1, "sleep", &["20"], Path::new("/etc/passwd"), None).unwrap_err();
        assert!(e.0.starts_with("It took too long"), "{e}");
    }
}
