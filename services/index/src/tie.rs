//! What a file is tied to: the project it's in, and the files it needs.

use std::io::Read;
use std::path::{Path, PathBuf};

/// Song and work files, by ending, and the app each is of.
pub const PROJECTS: [(&str, &str, &str); 10] = [
    ("kalibre", "Kalibre Song", "Kalibre"),
    ("rpp", "REAPER Project", "REAPER"),
    ("als", "Live Set", "Ableton Live"),
    ("dawproject", "DAWproject", "a DAW"),
    ("flp", "FL Studio Project", "FL Studio"),
    ("cpr", "Cubase Project", "Cubase"),
    ("bwproject", "Bitwig Project", "Bitwig Studio"),
    ("ardour", "Ardour Session", "Ardour"),
    ("blend", "Blender Project", "Blender"),
    ("kdenlive", "Kdenlive Project", "Kdenlive"),
];

pub fn project_kind(ending: &str) -> Option<(&'static str, &'static str)> {
    PROJECTS.iter().find(|(e, _, _)| *e == ending).map(|(_, k, a)| (*k, *a))
}

/// The files a project names that are really there. Projects say it in many
/// ways (JSON, XML, REAPER's own), but always as a name in quotes.
pub fn needs(project: &Path) -> Vec<PathBuf> {
    const MOST: u64 = 64 * 1024 * 1024;
    let Ok(file) = std::fs::File::open(project) else { return vec![] };
    let mut raw = vec![];
    if file.take(MOST).read_to_end(&mut raw).is_err() {
        return vec![];
    }
    if raw.starts_with(&[0x1f, 0x8b]) {
        let mut open = vec![];
        let _ = flate2::read::GzDecoder::new(&raw[..]).take(MOST * 4).read_to_end(&mut open);
        raw = open;
    }
    let text = String::from_utf8_lossy(&raw);
    let dir = project.parent().unwrap_or(Path::new("/"));
    let mut found: Vec<PathBuf> = vec![];
    for part in text.split('"') {
        // Nothing longer than a path, and only what ends like a file.
        if part.len() < 3 || part.len() > 1024 || part.contains('\n') || !part.rsplit(['/', '\\']).next().unwrap_or("").contains('.') {
            continue;
        }
        let name = part.replace("\\/", "/").replace("\\\\", "/").replace("&amp;", "&").replace("&apos;", "'");
        let name = name.strip_prefix("file://").unwrap_or(&name);
        let p = dir.join(name);
        if p.is_file() && p != project {
            let p = p.canonicalize().unwrap_or(p);
            if !found.contains(&p) {
                found.push(p);
            }
        }
    }
    found
}

/// The project a file belongs to: the nearest folder above it with a project
/// in it, or that is a repository. Never Home itself or a folder of everything.
pub fn project_of(file: &Path, home: &Path) -> Option<PathBuf> {
    let mut dir = file.parent()?;
    while dir.starts_with(home) && dir.parent() != Some(home) && dir != home {
        let marks = std::fs::read_dir(dir).ok()?.flatten().any(|e| {
            let n = e.file_name().to_string_lossy().to_lowercase();
            n == ".git" || n.rsplit_once('.').is_some_and(|(_, e)| project_kind(e).is_some())
        });
        if marks {
            return Some(dir.into());
        }
        dir = dir.parent()?;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn a_song_knows_its_sounds() {
        let home = std::env::temp_dir().join(format!("kos-tie-{}", std::process::id())).canonicalize().unwrap_or_else(|_| {
            let d = std::env::temp_dir().join(format!("kos-tie-{}", std::process::id()));
            std::fs::create_dir_all(&d).unwrap();
            d.canonicalize().unwrap()
        });
        let song = home.join("Music/Harbour");
        std::fs::create_dir_all(song.join("Audio")).unwrap();
        std::fs::create_dir_all(home.join("Music/Packs")).unwrap();
        let (inside, outside, other) = (song.join("Audio/take 1.wav"), home.join("Music/Packs/kick & bass.wav"), home.join("Music/Packs/other.wav"));
        for f in [&inside, &outside, &other] {
            std::fs::write(f, "x").unwrap();
        }
        let k = song.join("Harbour.kalibre");
        std::fs::write(&k, format!(r#"{{"kalibre":1,"name":"Harbour v1.2","clips":[{{"file":"Audio\/take 1.wav"}},{{"file":"{}"}},{{"file":"gone.wav"}}]}}"#, outside.display())).unwrap();
        assert_eq!(needs(&k), [inside.clone(), outside.clone()]);

        // The same from Live's zipped XML.
        let als = song.join("Harbour.als");
        let mut z = flate2::write::GzEncoder::new(std::fs::File::create(&als).unwrap(), Default::default());
        write!(z, r#"<Path Value="{}"/>"#, outside.to_string_lossy().replace('&', "&amp;")).unwrap();
        z.finish().unwrap();
        assert_eq!(needs(&als), [outside.clone()]);

        assert_eq!(project_of(&inside, &home), Some(song));
        assert_eq!(project_of(&outside, &home), None);
        std::fs::remove_dir_all(home).unwrap();
    }
}
