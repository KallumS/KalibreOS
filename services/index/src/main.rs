//! kos-index: knows what files are, and what goes with what.
//!
//! Folders stay exactly as the person made them. This only looks: it says a
//! WAV is a drum loop, a PDF an invoice, a folder one song's, and who, what,
//! when and which app a file is tied to. It works when the computer is idle,
//! never in the way of sound, and nothing it learns leaves the computer.

mod hear;
mod midi;
mod open;
mod read;
mod tie;

use kos_bus::{text, Fault, Hub, Peer, Result, Service};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

impl From<Sql> for Fault {
    fn from(e: Sql) -> Fault {
        Fault(format!("The index has a problem: {}. Rebuild it in Settings › Files.", e.0))
    }
}
struct Sql(rusqlite::Error);
trait Try<T> {
    fn or_say(self) -> Result<T>;
}
impl<T> Try<T> for rusqlite::Result<T> {
    fn or_say(self) -> Result<T> {
        self.map_err(|e| Sql(e).into())
    }
}

const TABLES: &str = "
PRAGMA journal_mode = WAL;
CREATE TABLE IF NOT EXISTS files (
  path TEXT PRIMARY KEY, folder TEXT NOT NULL, name TEXT NOT NULL, size INTEGER, changed INTEGER,
  family TEXT, kind TEXT, why TEXT, facts TEXT, corrected INTEGER DEFAULT 0, seen INTEGER DEFAULT 0);
CREATE INDEX IF NOT EXISTS by_kind ON files (kind);
CREATE INDEX IF NOT EXISTS by_folder ON files (folder);
CREATE TABLE IF NOT EXISTS ties (path TEXT, how TEXT, what TEXT, PRIMARY KEY (path, how, what)) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS by_tie ON ties (how, what);
CREATE VIRTUAL TABLE IF NOT EXISTS words USING fts5 (path UNINDEXED, said, tokenize = 'unicode61 remove_diacritics 2', prefix = '2 3');
";

struct Index {
    db: Mutex<Connection>,
    home: PathBuf,
    cache: PathBuf,
    hub: Hub,
}

/// What was made of one file.
struct Known {
    family: String,
    kind: String,
    why: String,
    facts: Value,
    ties: Vec<(&'static str, String)>,
    words: String,
}

fn day(secs: i64) -> String {
    // Howard Hinnant's days-to-date.
    let z = secs.div_euclid(86400) + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), m, d)
}

impl Index {
    fn open(db: &Path, home: PathBuf, cache: PathBuf, hub: Hub) -> Result<Index> {
        if let Some(d) = db.parent() {
            std::fs::create_dir_all(d)?;
        }
        let c = Connection::open(db).or_say()?;
        c.execute_batch(TABLES).or_say()?;
        Ok(Index { db: Mutex::new(c), home, cache, hub })
    }

    /// Looks into one file.
    fn know(&self, path: &Path, changed: i64) -> Known {
        let ending = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let family = open::family(&ending);
        let mut k = Known { family: family.into(), kind: String::new(), why: String::new(), facts: json!({}), ties: vec![], words: String::new() };
        let mut say = |kind: &str, why: String| {
            k.kind = kind.into();
            k.why = why;
        };
        match family {
            "sound" => {
                k.facts = open::facts(path).unwrap_or(json!({}));
                match open::samples(path, hear::RATE, 75) {
                    Ok(x) => {
                        let long = k.facts["seconds"].as_f64().unwrap_or(x.len() as f64 / hear::RATE as f64) as f32;
                        let h = hear::hear(&x, long, &name);
                        say(h.kind, h.why);
                        k.facts["bpm"] = json!(h.bpm);
                        k.facts["bars"] = json!(h.bars);
                        k.facts["key"] = json!(h.key);
                        k.facts["note"] = json!(h.note);
                    }
                    Err(e) => say("Unreadable Sound", e.0),
                }
            }
            "film" => {
                k.facts = open::facts(path).unwrap_or(json!({}));
                let screen = ["screen", "obs", "capture"].iter().any(|w| name.to_lowercase().contains(w));
                if screen { say("Screen Recording", "Its name says so.".into()) } else { say("Video", "It has moving pictures.".into()) }
            }
            "picture" => {
                k.facts = open::facts(path).unwrap_or(json!({}));
                let (w, h) = (k.facts["width"].as_u64().unwrap_or(0), k.facts["height"].as_u64().unwrap_or(0));
                let camera = open::within("magick", &["identify", "-format", "%[EXIF:Model]", "/in[0]"], path, None).map(|r| String::from_utf8_lossy(&r).trim().to_string()).unwrap_or_default();
                if name.to_lowercase().contains("screenshot") || name.to_lowercase().contains("screen shot") {
                    say("Screenshot", "Its name says so.".into());
                } else if !camera.is_empty() {
                    say("Photo", format!("Taken with {camera}."));
                    k.ties.push(("app", camera));
                } else if w == h && w >= 500 {
                    say("Artwork", format!("Square, {w} by {h}, as covers are."));
                } else {
                    say("Picture", if w > 0 { format!("{w} by {h}.") } else { String::new() });
                }
            }
            "paper" | "text" => {
                let t = if family == "paper" { open::paper_text(path, &ending) } else { head(path) };
                let known = if ["txt", "md"].contains(&ending.as_str()) || family == "paper" { read::read(&t) } else { None };
                match known {
                    Some((kind, why)) => {
                        say(kind, why);
                        if ["Invoice", "Receipt"].contains(&kind) {
                            k.facts["amount"] = json!(read::amount(&t));
                        }
                    }
                    None if family == "paper" => say("Document", String::new()),
                    None if ["txt", "md"].contains(&ending.as_str()) => say("Note", String::new()),
                    None => say("Code or Settings", format!("A .{ending} file.")),
                }
                if ending == "pdf" {
                    let info = open::within("pdfinfo", &["/in"], path, None).map(|r| String::from_utf8_lossy(&r).into_owned()).unwrap_or_default();
                    for l in info.lines() {
                        match l.split_once(':').map(|(a, b)| (a, b.trim().to_string())) {
                            Some(("Author", v)) if !v.is_empty() => k.ties.push(("person", v)),
                            Some(("Creator", v)) if !v.is_empty() => k.ties.push(("app", v)),
                            _ => {}
                        }
                    }
                }
                k.words = t.chars().take(20000).collect();
            }
            "midi" => match std::fs::read(path).ok().and_then(|b| midi::notes(&b)) {
                Some(m) => {
                    let (n, beats) = (m["notes"].as_array().map_or(0, |n| n.len()), m["beats"].as_f64().unwrap_or(0.0));
                    let kind = if beats > 128.0 { "MIDI Song" } else { "MIDI Idea" };
                    say(kind, format!("{n} notes over {:.0} bars.", (beats / 4.0).ceil()));
                    k.facts["bpm"] = m["bpm"].clone();
                }
                None => say("Unreadable MIDI", "It’s damaged, or isn’t MIDI.".into()),
            },
            "project" => {
                let (kind, app) = tie::project_kind(&ending).unwrap_or(("Project", ""));
                let needs = tie::needs(path);
                say(kind, format!("A project of {app}’s that uses {} file{}.", needs.len(), if needs.len() == 1 { "" } else { "s" }));
                k.ties.push(("app", app.into()));
                k.ties.extend(needs.into_iter().map(|p| ("needs", p.to_string_lossy().into_owned())));
            }
            "archive" => say("Archive", String::new()),
            "program" => say("App to Add", "Add it in Settings › Apps.".into()),
            "font" => say("Font", String::new()),
            _ => {}
        }
        for (tag, how) in [("artist", "person"), ("album_artist", "person"), ("composer", "person"), ("author", "person"), ("encoder", "app"), ("software", "app"), ("encoded_by", "app")] {
            if let Some(v) = k.facts["tags"][tag].as_str().map(str::trim).filter(|v| !v.is_empty()) {
                if how != "app" || an_app(v) {
                    k.ties.push((how, v.to_string()));
                }
            }
        }
        if let Some(p) = tie::project_of(path, &self.home) {
            k.ties.push(("project", p.to_string_lossy().into_owned()));
        }
        k.ties.push(("date", day(changed)));
        k
    }

    fn keep(&self, path: &Path, size: i64, changed: i64, seen: i64, k: Known) -> Result<()> {
        let mut db = self.db.lock().unwrap();
        let p = path.to_string_lossy().into_owned();
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let folder = path.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
        let t = db.transaction().or_say()?;
        // The person's own word for what it is stays.
        let own: Option<String> = t.query_row("SELECT kind FROM files WHERE path = ?1 AND corrected = 1", [&p], |r| r.get(0)).optional().or_say()?;
        let kind = own.clone().unwrap_or(k.kind);
        t.execute(
            "INSERT OR REPLACE INTO files (path, folder, name, size, changed, family, kind, why, facts, corrected, seen) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![p, folder, name, size, changed, k.family, kind, if own.is_some() { "You said so.".into() } else { k.why }, k.facts.to_string(), own.is_some(), seen],
        )
        .or_say()?;
        t.execute("DELETE FROM ties WHERE path = ?1", [&p]).or_say()?;
        t.execute("DELETE FROM words WHERE path = ?1", [&p]).or_say()?;
        let mut words = format!("{} {} ", name.replace(['_', '-', '.'], " "), kind);
        for (how, what) in &k.ties {
            t.execute("INSERT OR IGNORE INTO ties VALUES (?1, ?2, ?3)", params![p, how, what]).or_say()?;
            if ["person", "app"].contains(how) {
                words += &format!("{what} ");
            }
        }
        if let Some(b) = k.facts["bpm"].as_f64() {
            words += &format!("{b:.0} BPM {b:.0}bpm ");
        }
        for f in ["key", "note", "amount"] {
            words += &format!("{} ", k.facts[f].as_str().unwrap_or(""));
        }
        words += &k.words;
        t.execute("INSERT INTO words VALUES (?1, ?2)", params![p, words]).or_say()?;
        t.commit().or_say()
    }

    /// Goes through a folder, looking into what's new or changed.
    fn go_through(&self, root: &Path, seen: i64) -> Result<u32> {
        let mut looked = 0;
        let mut todo = vec![root.to_path_buf()];
        while let Some(dir) = todo.pop() {
            for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                let Ok(kind) = e.file_type() else { continue };
                if name.starts_with('.') || kind.is_symlink() || ["node_modules", "__pycache__", "target"].contains(&name.as_str()) {
                    continue;
                }
                if kind.is_dir() {
                    todo.push(e.path());
                    continue;
                }
                looked += u32::from(self.look(&e.path(), seen)?);
            }
        }
        Ok(looked)
    }

    /// One file; true if it was new or had changed.
    fn look(&self, path: &Path, seen: i64) -> Result<bool> {
        let Ok(m) = std::fs::metadata(path) else { return Ok(false) };
        if !m.is_file() {
            return Ok(false);
        }
        let changed = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
        let same = self
            .db
            .lock()
            .unwrap()
            .execute("UPDATE files SET seen = ?1 WHERE path = ?2 AND size = ?3 AND changed = ?4", params![seen, path.to_string_lossy(), m.len() as i64, changed])
            .or_say()?;
        if same > 0 {
            return Ok(false);
        }
        let known = self.know(path, changed);
        self.keep(path, m.len() as i64, changed, seen, known)?;
        Ok(true)
    }

    fn scan(&self) -> Result<u32> {
        let seen = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        let looked = self.go_through(&self.home, seen)?;
        let gone = {
            let db = self.db.lock().unwrap();
            db.execute("DELETE FROM ties WHERE path IN (SELECT path FROM files WHERE seen < ?1)", [seen]).or_say()?;
            db.execute("DELETE FROM words WHERE path IN (SELECT path FROM files WHERE seen < ?1)", [seen]).or_say()?;
            db.execute("DELETE FROM files WHERE seen < ?1", [seen]).or_say()?
        };
        if looked > 0 || gone > 0 {
            self.hub.tell("changed", json!({"looked": looked, "gone": gone}));
        }
        Ok(looked)
    }

    fn rows(&self, sql: &str, p: &[&dyn rusqlite::ToSql]) -> Result<Vec<Value>> {
        let db = self.db.lock().unwrap();
        let mut q = db.prepare(sql).or_say()?;
        let rows = q
            .query_map(p, |r| {
                let facts: String = r.get(6)?;
                Ok(json!({"path": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "size": r.get::<_, i64>(2)?, "changed": r.get::<_, i64>(3)?,
                          "family": r.get::<_, String>(4)?, "kind": r.get::<_, String>(5)?, "facts": serde_json::from_str::<Value>(&facts).unwrap_or(Value::Null),
                          "why": r.get::<_, String>(7)?}))
            })
            .or_say()?
            .collect::<rusqlite::Result<Vec<_>>>()
            .or_say()?;
        Ok(rows)
    }

    /// Everything a file is tied to, each with what else is.
    fn about(&self, path: &str) -> Result<Value> {
        let mut found = self.rows(&format!("SELECT {ROW} FROM files f WHERE path = ?1"), &[&path])?;
        if found.is_empty() {
            self.look(Path::new(path), i64::MAX)?;
            found = self.rows(&format!("SELECT {ROW} FROM files f WHERE path = ?1"), &[&path])?;
        }
        let mut file = found.pop().ok_or("KalibreOS hasn’t looked at this file yet.")?;
        let ties: Vec<(String, String)> = {
            let db = self.db.lock().unwrap();
            let mut q = db.prepare("SELECT how, what FROM ties WHERE path = ?1 ORDER BY how, what").or_say()?;
            let t = q.query_map([path], |r| Ok((r.get(0)?, r.get(1)?))).or_say()?.flatten().collect();
            t
        };
        let mut groups = vec![];
        for (how, what) in ties.iter().filter(|(h, _)| h != "needs") {
            let others = self.count("SELECT count(*) FROM ties WHERE how = ?1 AND what = ?2 AND path != ?3", &[how, what, &path])?;
            groups.push(json!({"how": how, "what": what, "others": others}));
        }
        let needs = self.rows(&format!("SELECT {ROW} FROM files f JOIN ties t ON t.what = f.path WHERE t.how = 'needs' AND t.path = ?1 ORDER BY f.name"), &[&path])?;
        let used = self.rows(&format!("SELECT {ROW} FROM files f JOIN ties t ON t.path = f.path WHERE t.how = 'needs' AND t.what = ?1 ORDER BY f.name"), &[&path])?;
        file["ties"] = json!(groups);
        file["needs"] = json!(needs);
        file["used_by"] = json!(used);
        Ok(file)
    }

    fn count(&self, sql: &str, p: &[&dyn rusqlite::ToSql]) -> Result<i64> {
        self.db.lock().unwrap().query_row(sql, p, |r| r.get(0)).or_say()
    }

    fn pairs(&self, sql: &str, p: &[&dyn rusqlite::ToSql]) -> Result<Value> {
        let db = self.db.lock().unwrap();
        let mut q = db.prepare(sql).or_say()?;
        let v: Vec<Value> = q.query_map(p, |r| Ok(json!({"what": r.get::<_, String>(0)?, "count": r.get::<_, i64>(1)?}))).or_say()?.flatten().collect();
        Ok(json!(v))
    }

    fn search(&self, words: &str) -> Result<Value> {
        // Each word, or the start of one; what the person types is never search code.
        let q: Vec<String> = words.split_whitespace().map(|w| format!("\"{}\"*", w.replace('"', ""))).filter(|w| w.len() > 3).collect();
        if q.is_empty() {
            return Ok(json!([]));
        }
        Ok(json!(self.rows(&format!("SELECT {ROW} FROM words w JOIN files f ON f.path = w.path WHERE words MATCH ?1 ORDER BY rank LIMIT 300"), &[&q.join(" ")])?))
    }

    fn correct(&self, path: &str, kind: &str) -> Result<Value> {
        let n = self.db.lock().unwrap().execute("UPDATE files SET kind = ?2, why = 'You said so.', corrected = 1 WHERE path = ?1", params![path, kind]).or_say()?;
        if n == 0 {
            return Err("KalibreOS hasn’t looked at this file yet.".into());
        }
        self.hub.tell("changed", json!({"path": path}));
        Ok(json!(true))
    }
}

const ROW: &str = "f.path, f.name, f.size, f.changed, f.family, f.kind, f.facts, f.why";

impl Service for Index {
    fn call(&self, _: &Peer, method: &str, p: &Value) -> Result<Value> {
        match method {
            "kinds" => self.pairs("SELECT kind, count(*) FROM files WHERE kind != '' GROUP BY kind ORDER BY kind", &[]),
            "of_kind" => Ok(json!(self.rows(&format!("SELECT {ROW} FROM files f WHERE kind = ?1 ORDER BY name COLLATE NOCASE LIMIT 2000"), &[&text(p, "kind")?])?)),
            // Every project, person, app or date, and how much is tied to each.
            "groups" => self.pairs("SELECT what, count(*) FROM ties WHERE how = ?1 GROUP BY what ORDER BY what COLLATE NOCASE", &[&text(p, "how")?]),
            "connected" => Ok(json!(self.rows(
                &format!("SELECT {ROW} FROM files f JOIN ties t ON t.path = f.path WHERE t.how = ?1 AND t.what = ?2 ORDER BY f.kind, f.name COLLATE NOCASE LIMIT 2000"),
                &[&text(p, "how")?, &text(p, "what")?]
            )?)),
            "in_folder" => Ok(json!(self.rows(&format!("SELECT {ROW} FROM files f WHERE folder = ?1"), &[&text(p, "folder")?])?)),
            "about" => self.about(text(p, "path")?),
            "search" => self.search(text(p, "words")?),
            "preview" => open::preview(Path::new(text(p, "path")?), &self.cache),
            "correct" => self.correct(text(p, "path")?, text(p, "kind")?),
            "status" => Ok(json!({"files": self.count("SELECT count(*) FROM files", &[])?, "ties": self.count("SELECT count(*) FROM ties", &[])?})),
            "scan" => Ok(json!({"looked": self.scan()?})),
            _ => Err(Fault(format!("Files has no “{method}”."))),
        }
    }
}

fn head(path: &Path) -> String {
    use std::io::Read;
    let mut b = vec![];
    let _ = std::fs::File::open(path).map(|f| f.take(200_000).read_to_end(&mut b));
    String::from_utf8_lossy(&b).into_owned()
}

/// This thread, and whatever it starts, only when nothing else wants the
/// computer or its drive. What the person asks to see doesn't wait like this.
fn only_when_idle() {
    let p = libc::sched_param { sched_priority: 0 };
    let idle_drive = 3 << 13; // IOPRIO_CLASS_IDLE
    unsafe {
        libc::sched_setscheduler(0, libc::SCHED_IDLE, &p);
        libc::setpriority(libc::PRIO_PROCESS, 0, 19);
        libc::syscall(libc::SYS_ioprio_set, 1, 0, idle_drive);
    }
}

fn main() -> Result<()> {
    let hub = Hub::default();
    let cache = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or(kos_bus::home().join(".cache")).join("kalibre/previews");
    let index = Arc::new(Index::open(&kos_bus::data_dir().join("index.db"), kos_bus::home(), cache, hub.clone())?);
    let i = index.clone();
    std::thread::spawn(move || {
        only_when_idle();
        loop {
            if let Err(e) = i.scan() {
                eprintln!("kos-index: {e}");
            }
            std::thread::sleep(Duration::from_secs(60));
        }
    });
    kos_bus::serve("index", index, hub, false)
}

/// Whether what a file says made it is an app a person would know. Often it's
/// only the library that packed the bytes.
fn an_app(said: &str) -> bool {
    let s = said.to_lowercase();
    // "Lavf63", "LAME3.100": the name, then its number at once.
    let packer = |name: &str| s.strip_prefix(name).is_some_and(|r| !r.starts_with(|c: char| c.is_alphabetic()));
    !["lavf", "lavc", "lame"].into_iter().any(packer) && !["libvorbis", "libflac", "libopus", "libx26"].iter().any(|l| s.contains(l))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(name: &str) -> (Index, PathBuf) {
        let d = std::env::temp_dir().join(format!("kos-index-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("home/Music/Harbour/Audio")).unwrap();
        let home = d.join("home").canonicalize().unwrap();
        (Index::open(&d.join("i.db"), home.clone(), d.join("cache"), Hub::default()).unwrap(), home)
    }

    #[test]
    fn only_looking_through_waits_its_turn() {
        let policy = || unsafe { libc::sched_getscheduler(0) };
        let looking = std::thread::spawn(move || {
            only_when_idle();
            policy()
        });
        assert_eq!(looking.join().unwrap(), libc::SCHED_IDLE);
        assert_eq!(policy(), libc::SCHED_OTHER);
    }

    #[test]
    fn dates() {
        assert_eq!(day(0), "1970-01-01");
        assert_eq!(day(1_798_070_399), "2026-12-23");
        assert_eq!(day(951_782_400), "2000-02-29");
    }

    #[test]
    fn a_library_isnt_an_app() {
        for l in ["Lavf63.1.102", "Lavc63.1.102 libx264", "LAME3.100", "LAME 64bits version 3.100", "Xiph.Org libVorbis I 20200704", "reference libFLAC 1.4.3", "libopus 1.5"] {
            assert!(!an_app(l), "{l}");
        }
        for a in ["REAPER v7.2", "Logic Pro 11.1", "Kalibre", "Adobe Photoshop 26.0", "Lavender Editor", "Library Studio"] {
            assert!(an_app(a), "{a}");
        }
    }

    #[test]
    fn finds_connects_and_corrects() {
        let (i, home) = index("all");
        let song = home.join("Music/Harbour/Harbour.kalibre");
        let words = home.join("Music/Harbour/words.txt");
        std::fs::write(&words, "[Verse 1]\nHarbour lights\n[Chorus]\nCome home").unwrap();
        std::fs::write(home.join("Music/Harbour/Audio/notes.md"), "tidy up").unwrap();
        std::fs::write(&song, r#"{"kalibre":1,"files":["words.txt"]}"#).unwrap();
        assert_eq!(i.scan().unwrap(), 3);
        assert_eq!(i.scan().unwrap(), 0, "nothing is looked at twice");

        let w = words.to_string_lossy().into_owned();
        let a = i.about(&w).unwrap();
        assert_eq!((a["kind"].as_str(), a["used_by"][0]["name"].as_str()), (Some("Lyrics"), Some("Harbour.kalibre")));
        assert!(a["ties"].as_array().unwrap().iter().any(|t| t["how"] == "project" && t["others"] == 2));
        assert_eq!(i.search("harb lyr").unwrap()[0]["name"], "words.txt");
        assert_eq!(i.search("\" OR * NEAR(").unwrap().as_array().map(|a| a.len()), Some(0));

        // Told it's a poem, it stays a poem when the file changes.
        i.correct(&w, "Poem").unwrap();
        std::fs::write(&words, "[Verse 1]\nLonger now\n[Chorus]\nCome home again").unwrap();
        assert_eq!(i.scan().unwrap(), 1);
        assert_eq!(i.about(&w).unwrap()["kind"], "Poem");
        std::fs::remove_file(&words).unwrap();
        i.scan().unwrap();
        assert_eq!(i.count("SELECT count(*) FROM files", &[]).unwrap(), 2);
    }
}
