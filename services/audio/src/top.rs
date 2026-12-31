//! What pw-top says, once a second: what each device and app is doing, what
//! the engine is really running at, and which blocks came late.

use std::collections::BTreeMap;

pub const RATES: [u32; 6] = [44100, 48000, 88200, 96000, 176400, 192000];

#[derive(Debug, PartialEq, Clone)]
pub struct Top {
    pub id: u64,
    pub name: String,
    pub running: bool,
    /// It sets the pace, as a device does; the rest follow one.
    pub leads: bool,
    pub size: u32,
    pub rate: u32,
    /// What the hardware itself was opened at, when it says.
    pub own_rate: Option<u32>,
    pub load: f64,
    pub late: u64,
}

/// A new reading starts here.
pub fn heading(line: &str) -> bool {
    line.split_whitespace().take(2).eq(["S", "ID"])
}

/// `R   50   64  48000 12.0us 3.1us 0.01 0.00  2  S32LE 2 48000  + name`
pub fn line(line: &str) -> Option<Top> {
    let w: Vec<&str> = line.split_whitespace().collect();
    // t and T are running too: with JACK's transport starting, or rolling.
    if w.len() < 9 || !["S", "I", "R", "C", "E", "t", "T", "!"].contains(&w[0]) {
        return None;
    }
    let rest = &w[9..];
    let own_rate = match rest {
        // Cut short after 16 letters, a rate isn't one of these any more.
        [_, channels, rate, ..] if channels.parse::<u32>().is_ok() => rate.parse().ok().filter(|r| RATES.contains(r)),
        _ => None,
    };
    Some(Top {
        id: w[1].parse().ok()?, // the heading says ID here
        name: rest.last().unwrap_or(&"").to_string(),
        running: ["R", "t", "T"].contains(&w[0]),
        leads: !rest.iter().any(|x| ["+", "="].contains(x)),
        size: w[2].parse().unwrap_or(0),
        rate: w[3].parse().unwrap_or(0),
        own_rate,
        load: w[7].parse().unwrap_or(0.0),
        late: w[8].parse().ok()?,
    })
}

/// How many blocks each device and app has been late with. Kept apart: added
/// together, an app that closes takes its count away with it, and hides what's
/// late elsewhere.
#[derive(Default)]
pub struct Late(BTreeMap<(u64, String), u64>);

impl Late {
    /// How many are new since the last reading.
    pub fn new_in(&mut self, seen: &[Top]) -> u64 {
        let mut new = 0;
        let mut now = BTreeMap::new();
        for t in seen {
            // Its number can be given to another once it's gone, so its name counts too.
            let key = (t.id, t.name.clone());
            let kept = match self.0.get(&key) {
                // First seen: what came before isn't news.
                None => t.late,
                // pw-top says 0 for what's been idle a while, then what it said before.
                Some(&before) if t.late == 0 => before,
                Some(&before) => {
                    // Fewer than before: it started again from nothing.
                    new += if t.late >= before { t.late - before } else { t.late };
                    t.late
                }
            };
            now.insert(key, kept);
        }
        self.0 = now;
        new
    }
}

/// What the engine is really doing, as against what it was asked for.
#[derive(Debug, PartialEq, Clone)]
pub struct Now {
    pub device: String,
    pub size: u32,
    pub rate: u32,
    pub own_rate: Option<u32>,
}

impl Now {
    /// What isn't as it was asked for, in words.
    pub fn differs(&self, size: u32, rate: u32) -> Option<String> {
        let khz = |r: u32| format!("{} kHz", f64::from(r) / 1000.0);
        if rate != 0 && self.rate != rate {
            let (now, asked) = (khz(self.rate), khz(rate));
            return Some(format!("“{}” is running at {now}, not the {asked} chosen. Choose {now}, or another rate it has.", self.device));
        }
        if self.size != size {
            return Some(format!("“{}” is running with a buffer of {} samples, not {size}. It may not be able to use {size}.", self.device, self.size));
        }
        let own = self.own_rate.filter(|own| rate != 0 && *own != self.rate)?;
        Some(format!("“{}” itself is running at {}, so sound at {} is converted on the way. Choose {} to stop that.", self.device, khz(own), khz(self.rate), khz(own)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_pw_top() {
        let t = line("R   50     64  48000   12.0us   3.1us  0.01  0.25    2    S32LE 2 48000 test-out").unwrap();
        assert_eq!(t, Top { id: 50, name: "test-out".into(), running: true, leads: true, size: 64, rate: 48000, own_rate: Some(48000), load: 0.25, late: 2 });
        assert_eq!(line("S   30      0      0    ---     ---   ---   ---     0                  Dummy-Driver").unwrap().load, 0.0);
        assert!(heading("S   ID  QUANT   RATE    WAIT    BUSY   W/Q   B/Q  ERR FORMAT           NAME "));
        assert!(line("S   ID  QUANT   RATE    WAIT    BUSY   W/Q   B/Q  ERR FORMAT           NAME ").is_none());
        let app = line("R   61      0      0   12.0us   3.1us  0.01  0.25    0    F32P 2 48000  + Kalibre").unwrap();
        assert!(!app.leads && app.name == "Kalibre");
        // Cut off by pw-top: 48000 as 4800.
        assert_eq!(line("R   50     64  48000   12.0us   3.1us  0.01  0.25    2 S24_32LE 10 4800 desk").unwrap().own_rate, None);
    }

    #[test]
    fn a_song_playing_by_jacks_transport_is_playing() {
        for s in ["t", "T"] {
            let t = line(&format!("{s}   50     64  48000   12.0us   3.1us  0.01  0.25    7    S32LE 2 48000 card")).unwrap();
            assert!(t.running && t.late == 7);
        }
    }

    fn at(id: u64, name: &str, late: u64) -> Top {
        Top { id, name: name.into(), running: true, leads: false, size: 0, rate: 0, own_rate: None, load: 0.0, late }
    }

    #[test]
    fn an_app_closing_doesnt_hide_whats_late_elsewhere() {
        let mut l = Late::default();
        assert_eq!(l.new_in(&[at(1, "card", 0), at(2, "Browser", 40)]), 0, "what came before isn’t news");
        assert_eq!(l.new_in(&[at(1, "card", 3)]), 3, "added together this was 40 then 3: nothing new");
        assert_eq!(l.new_in(&[at(1, "card", 3), at(2, "Browser", 5)]), 0, "back again, and counted from there");
        assert_eq!(l.new_in(&[at(1, "card", 4), at(2, "Browser", 6)]), 2);
    }

    #[test]
    fn counts_that_start_again_are_followed() {
        let mut l = Late::default();
        l.new_in(&[at(1, "card", 10)]);
        assert_eq!(l.new_in(&[at(1, "card", 2)]), 2);
        assert_eq!(l.new_in(&[at(1, "card", 0)]), 0);
        assert_eq!(l.new_in(&[at(1, "card", 2)]), 0, "idle for a while, then as it was");
        assert_eq!(l.new_in(&[at(1, "other", 50)]), 0, "another, given the same number");
    }

    #[test]
    fn says_when_the_engine_isnt_doing_what_was_asked() {
        let now = |size, rate, own_rate| Now { device: "Studio Interface".into(), size, rate, own_rate };
        assert_eq!(now(64, 48000, Some(48000)).differs(64, 48000), None);
        assert_eq!(now(64, 96000, None).differs(64, 96000), None);
        assert_eq!(now(64, 44100, Some(48000)).differs(64, 0), None, "whatever is played was asked for");
        assert_eq!(now(64, 48000, None).differs(64, 96000).unwrap(), "“Studio Interface” is running at 48 kHz, not the 96 kHz chosen. Choose 48 kHz, or another rate it has.");
        assert!(now(256, 48000, None).differs(64, 48000).unwrap().contains("256 samples, not 64"));
        assert!(now(64, 96000, Some(48000)).differs(64, 96000).unwrap().contains("converted"));
    }
}
