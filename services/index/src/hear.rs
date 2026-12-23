//! Listening to a sound to say what it is: a drum loop, a kick, a song.
//! Every answer comes with what it was judged by, so a wrong one can be seen
//! to be wrong (and corrected: the person's word always wins).

use rustfft::{num_complex::Complex, FftPlanner};

pub const RATE: usize = 22050;
const SIZE: usize = 1024;
const HOP: usize = 256;
const FRAME: f32 = HOP as f32 / RATE as f32;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Heard {
    pub kind: &'static str,
    pub why: String,
    pub bpm: Option<f32>,
    pub bars: Option<u32>,
    pub key: Option<String>,
    pub note: Option<String>,
}

const NOTES: [&str; 12] = ["C", "C♯", "D", "E♭", "E", "F", "F♯", "G", "A♭", "A", "B♭", "B"];

struct Picture {
    frames: Vec<Vec<f32>>, // magnitudes
    onsets: Vec<f32>,      // seconds
    rise: Vec<f32>,        // how much came in, each frame
    drumlike: f32,         // 0 all held notes, 1 all hits
    low: f32,              // the part of its energy below 150 Hz
    high: f32,             // and above 5 kHz
}

fn median(v: &mut [f32]) -> f32 {
    let m = v.len() / 2;
    *v.select_nth_unstable_by(m, f32::total_cmp).1
}

fn picture(x: &[f32]) -> Picture {
    let fft = FftPlanner::new().plan_fft_forward(SIZE);
    let window: Vec<f32> = (0..SIZE).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / SIZE as f32).cos()).collect();
    let mut padded = vec![0.0; SIZE / 2];
    padded.extend_from_slice(x);
    padded.extend(std::iter::repeat_n(0.0, SIZE));
    let frames: Vec<Vec<f32>> = padded
        .windows(SIZE)
        .step_by(HOP)
        .map(|w| {
            let mut b: Vec<Complex<f32>> = w.iter().zip(&window).map(|(s, w)| Complex::new(s * w, 0.0)).collect();
            fft.process(&mut b);
            b[..SIZE / 2].iter().map(|c| c.norm()).collect()
        })
        .collect();

    let mut rise = vec![0.0f32; frames.len()];
    for t in 1..frames.len() {
        rise[t] = frames[t].iter().zip(&frames[t - 1]).map(|(a, b)| ((1.0 + 10.0 * a).ln() - (1.0 + 10.0 * b).ln()).max(0.0)).sum();
    }
    rise[0] = frames.first().map(|f| f.iter().map(|a| (1.0 + 10.0 * a).ln()).sum()).unwrap_or(0.0);
    let most = rise.iter().copied().fold(0.0, f32::max);
    let mut onsets: Vec<f32> = vec![];
    for t in 0..rise.len() {
        let around = &rise[t.saturating_sub(8)..(t + 9).min(rise.len())];
        let usual = around.iter().sum::<f32>() / around.len() as f32;
        let top = rise[t.saturating_sub(3)..(t + 4).min(rise.len())].iter().all(|r| *r <= rise[t]);
        let at = t as f32 * FRAME;
        if top && rise[t] > usual * 1.6 && rise[t] > most * 0.12 && onsets.last().is_none_or(|l| at - l > 0.05) {
            onsets.push(at);
        }
    }

    // A held note is a line along time, a hit a line across pitch.
    let (mut held, mut hit) = (1e-9f32, 1e-9f32);
    let (mut low, mut high, mut all) = (0.0f32, 0.0f32, 1e-9f32);
    let bin = RATE as f32 / SIZE as f32;
    for t in 0..frames.len() {
        for f in (1..SIZE / 2).step_by(2) {
            let m = frames[t][f];
            // A kick rings on one low pitch and is still a drum: judged above it.
            if (f as f32) * bin < 200.0 {
                continue;
            }
            let mut along: Vec<f32> = (t.saturating_sub(8)..(t + 9).min(frames.len())).map(|u| frames[u][f]).collect();
            let mut across: Vec<f32> = frames[t][f.saturating_sub(8)..(f + 9).min(SIZE / 2)].to_vec();
            let (h, p) = (median(&mut along), median(&mut across));
            if h > p { held += m } else { hit += m }
        }
        for (f, m) in frames[t].iter().enumerate() {
            let e = m * m;
            all += e;
            let hz = f as f32 * bin;
            if hz < 150.0 { low += e }
            if hz > 5000.0 { high += e }
        }
    }
    Picture { frames, onsets, rise, drumlike: hit / (hit + held), low: low / all, high: high / all }
}

/// The key, if one stands out (Krumhansl's profiles).
fn key(p: &Picture) -> Option<String> {
    let major = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88];
    let minor = [6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17];
    let mut chroma = [0.0f32; 12];
    for f in &p.frames {
        for (i, m) in f.iter().enumerate().skip(5).take(230) {
            let midi = 69.0 + 12.0 * (i as f32 * RATE as f32 / SIZE as f32 / 440.0).log2();
            if (midi - midi.round()).abs() < 0.35 {
                chroma[(midi.round() as i32).rem_euclid(12) as usize] += m;
            }
        }
    }
    let like = |profile: &[f32; 12], root: usize| {
        let a: Vec<f32> = (0..12).map(|i| chroma[(i + root) % 12]).collect();
        let (ma, mb) = (a.iter().sum::<f32>() / 12.0, profile.iter().sum::<f32>() / 12.0);
        let top: f32 = a.iter().zip(profile).map(|(x, y)| (x - ma) * (y - mb)).sum();
        let bottom = (a.iter().map(|x| (x - ma).powi(2)).sum::<f32>() * profile.iter().map(|y| (y - mb).powi(2)).sum::<f32>()).sqrt();
        top / bottom.max(1e-9)
    };
    let mut all: Vec<(f32, String)> = (0..12)
        .flat_map(|r| [(like(&major, r), format!("{} major", NOTES[r])), (like(&minor, r), format!("{} minor", NOTES[r]))])
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    (all[0].0 > 0.65 && all[0].0 - all[1].0 > 0.03).then(|| all[0].1.clone())
}

/// One note's pitch, by how the wave repeats. Middle C is C3, as in Kalibre.
fn note(x: &[f32]) -> Option<String> {
    let from = (RATE / 20).min(x.len() / 4);
    let part = &x[from..(from + 4096).min(x.len())];
    if part.len() < 2048 {
        return None;
    }
    let n = part.len() / 2;
    let at = |lag: usize| -> f32 {
        let (mut ab, mut aa, mut bb) = (0.0, 1e-9, 1e-9);
        for i in 0..n {
            ab += part[i] * part[i + lag];
            aa += part[i] * part[i];
            bb += part[i + lag] * part[i + lag];
        }
        ab / f32::sqrt(aa * bb)
    };
    let all: Vec<f32> = (0..(RATE / 40).min(n)).map(at).collect();
    let best = all.iter().skip(10).copied().fold(0.0, f32::max);
    let lag = (11..all.len() - 1).find(|&l| all[l] > best * 0.95 && all[l] >= all[l - 1] && all[l] >= all[l + 1])?;
    let (a, b, c) = (all[lag - 1], all[lag], all[lag + 1]);
    let fine = lag as f32 + 0.5 * (a - c) / (a - 2.0 * b + c).min(-1e-9);
    let midi = (69.0 + 12.0 * (RATE as f32 / fine / 440.0).log2()).round() as i32;
    (best > 0.8 && (12..120).contains(&midi)).then(|| format!("{}{}", NOTES[(midi % 12) as usize], midi / 12 - 2))
}

/// Does it last a whole number of bars, with its hits on the beat's grid?
/// (tempo, bars, how well it fits 0-1)
fn bars(p: &Picture, long: f32) -> Option<(f32, u32, f32)> {
    let mut best: Option<(f32, u32, f32)> = None;
    for n in [1u32, 2, 4, 8, 16, 32] {
        let bpm = n as f32 * 4.0 * 60.0 / long;
        if !(70.0..=180.0).contains(&bpm) {
            continue;
        }
        let step = 60.0 / bpm / 4.0; // sixteenths
        let on = |s: f32| p.onsets.iter().filter(|o| ((*o / s) - (*o / s).round()).abs() * s < 0.022).count() as f32;
        // By chance this many would land: a fast grid mustn't win by being fine.
        let chance = (0.044 / step).min(0.9);
        let fit = ((on(step) / p.onsets.len() as f32) - chance) / (1.0 - chance);
        // Beats are heavier than what's between them.
        let weight = |s: f32| {
            let v: Vec<f32> = (0..(long / s) as usize).map(|i| p.rise.get((i as f32 * s / FRAME).round() as usize).copied().unwrap_or(0.0)).collect();
            v.iter().sum::<f32>() / v.len().max(1) as f32
        };
        let beat = 60.0 / bpm;
        let fit = fit + 0.1 * (weight(beat) / (weight(step) + 1e-6)).min(2.0) - 0.002 * (bpm - 115.0).abs();
        if best.is_none_or(|b| fit > b.2) {
            best = Some((bpm, n, fit));
        }
    }
    best
}

/// `long` is the whole file's length; `x` may be only its first minute.
pub fn hear(x: &[f32], long: f32, name: &str) -> Heard {
    let top = x.iter().fold(0.0f32, |a, b| a.max(b.abs()));
    if x.len() < 64 || top < 1e-4 {
        return Heard { kind: "Silence", why: "There’s nothing to hear in it.".into(), ..Default::default() };
    }
    let p = picture(x);
    let hits = p.onsets.len();
    let mut h = Heard::default();
    let named = |words: &[&str]| words.iter().any(|w| name.to_lowercase().contains(w));
    let tonal = p.drumlike < 0.5;

    if long > 75.0 {
        h.kind = if hits > 20 { "Song" } else { "Ambience" };
        h.why = format!("{}:{:02} long, {}", long as u32 / 60, long as u32 % 60, if hits > 20 { "with a beat or notes all through." } else { "with few beginnings in it." });
        h.key = key(&p);
        return h;
    }
    // The part that can be heard: a one-shot's own length, without its silence.
    let sounding = x.iter().rposition(|s| s.abs() > top * 0.01).unwrap_or(0) as f32 / RATE as f32;
    let to_the_end = sounding > long * 0.8;

    if hits <= 2 && sounding < 6.0 {
        h.note = if tonal || p.low > 0.5 { note(x) } else { None };
        h.kind = if named(&["kick", "bass drum"]) || (p.low > 0.55 && sounding < 1.2 && !(tonal && named(&["bass", "808", "sub"]))) {
            "Kick"
        } else if named(&["hat", "hh", "cymbal", "ride", "crash"]) || p.high > 0.7 {
            "Hi-Hat or Cymbal"
        } else if named(&["snare", "clap", "rim"]) || (!tonal && sounding < 0.8) {
            "Snare or Clap"
        } else {
            "One-Shot"
        };
        h.why = format!("One sound, {sounding:.1} seconds{}.", match h.kind {
            "Kick" => ", most of it low",
            "Hi-Hat or Cymbal" => ", most of it high",
            _ if h.note.is_some() => ", at one pitch",
            _ => "",
        });
        return h;
    }
    if let Some((bpm, n, fit)) = bars(&p, long).filter(|_| hits >= 3 && to_the_end && p.onsets[0] < 0.06) {
        if fit > 0.6 || (fit > 0.4 && named(&["loop", "bpm"])) {
            h.bpm = Some((bpm * 10.0).round() / 10.0);
            h.bars = Some(n);
            h.kind = if !tonal || named(&["drum", "break", "beat", "perc"]) { "Drum Loop" } else { "Loop" };
            h.key = if tonal { key(&p) } else { None };
            h.why = format!("Lasts exactly {n} bar{} at {:.0} BPM, and its {hits} hits fall on the beat’s grid.", if n == 1 { "" } else { "s" }, bpm);
            return h;
        }
    }
    h.kind = if hits as f32 / long < 0.3 { "Ambience" } else { "Recording" };
    h.key = if tonal { key(&p) } else { None };
    h.why = format!("{long:.0} seconds that don’t repeat in bars.");
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(seed: &mut u32) -> f32 {
        *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        *seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
    fn add(out: &mut [f32], at: f32, sound: impl Fn(f32, f32) -> f32) {
        let mut seed = 7;
        let from = (at * RATE as f32) as usize;
        for (i, o) in out.iter_mut().enumerate().skip(from) {
            *o += sound((i - from) as f32 / RATE as f32, noise(&mut seed));
        }
    }
    fn kick(t: f32, _: f32) -> f32 {
        (std::f32::consts::TAU * (50.0 * t + 8.0 * (1.0 - (-t * 30.0).exp()) / 3.0)).sin() * (-t * 9.0).exp()
    }
    fn snare(t: f32, n: f32) -> f32 {
        n * 0.6 * (-t * 18.0).exp()
    }
    fn hat(t: f32, n: f32) -> f32 {
        n * (std::f32::consts::TAU * 9000.0 * t).sin() * 0.3 * (-t * 60.0).exp()
    }
    fn tone(hz: f32) -> impl Fn(f32, f32) -> f32 {
        move |t, _| (1..5).map(|k| (std::f32::consts::TAU * hz * k as f32 * t).sin() / k as f32).sum::<f32>() * 0.3 * (-t * 1.5).exp()
    }
    fn drums(bpm: f32, bars: u32) -> Vec<f32> {
        let beat = 60.0 / bpm;
        let mut x = vec![0.0; (bars as f32 * 4.0 * beat * RATE as f32) as usize];
        for b in 0..bars * 4 {
            let t = b as f32 * beat;
            if b % 2 == 0 { add(&mut x, t, kick) } else { add(&mut x, t, snare) }
            add(&mut x, t, hat);
            add(&mut x, t + beat / 2.0, hat);
        }
        x
    }
    fn long(x: &[f32]) -> f32 {
        x.len() as f32 / RATE as f32
    }

    #[test]
    fn drums_and_notes_are_far_apart() {
        let melody = {
            let mut x = vec![0.0; RATE * 4];
            for i in 0..12 {
                add(&mut x, i as f32 * 0.33, tone(200.0 + 30.0 * i as f32));
            }
            x
        };
        let (d, m) = (picture(&drums(110.0, 2)).drumlike, picture(&melody).drumlike);
        println!("drums {d:.2}, melody {m:.2}");
        assert!(d > 0.6 && m < 0.4, "drums {d:.2}, melody {m:.2}");
    }

    #[test]
    fn a_drum_loop_and_its_tempo() {
        for (bpm, n) in [(92.0, 2), (120.0, 4), (140.0, 2), (174.0, 4)] {
            let x = drums(bpm, n);
            let h = hear(&x, long(&x), "audio 01");
            assert_eq!(h.kind, "Drum Loop", "{bpm} BPM: {h:?}");
            // Half or double is the same loop felt otherwise; the bars go with it.
            let got = h.bpm.unwrap();
            assert!([0.5, 1.0, 2.0].iter().any(|m| (got - bpm * m).abs() < 0.6), "{bpm} heard as {got}");
        }
    }

    #[test]
    fn cut_short_it_isnt_a_loop() {
        let x = drums(120.0, 4);
        let cut = &x[..(x.len() as f32 * 0.87) as usize];
        assert_ne!(hear(cut, long(cut), "take 3").kind, "Drum Loop");
    }

    #[test]
    fn single_sounds() {
        let one = |s: &dyn Fn(f32, f32) -> f32, secs: f32| {
            let mut x = vec![0.0; (secs * RATE as f32) as usize];
            add(&mut x, 0.0, s);
            hear(&x, secs, "x")
        };
        assert_eq!(one(&kick, 1.0).kind, "Kick");
        assert_eq!(one(&snare, 0.5).kind, "Snare or Clap");
        let last = std::cell::Cell::new((0.0, 0.0));
        let real_hat = |t: f32, n: f32| {
            let (a, b) = last.replace((n, last.get().0));
            0.2 * (n - 2.0 * a + b) * (-t * 60.0).exp()
        };
        assert_eq!(one(&real_hat, 0.3).kind, "Hi-Hat or Cymbal");
        let a = one(&tone(220.0), 2.0);
        assert_eq!((a.kind, a.note.as_deref()), ("One-Shot", Some("A2")), "{a:?}"); // 57: middle C, 60, is C3
        assert_eq!(hear(&vec![0.0; RATE], 1.0, "x").kind, "Silence");
    }

    #[test]
    fn a_melody_in_a_key_is_a_loop_not_drums() {
        // C major, eighths at 100 BPM, two bars.
        let step = 0.3;
        let mut x = vec![0.0; (16.0 * step * RATE as f32) as usize];
        for (i, semis) in [0, 4, 7, 12, 11, 7, 4, 7, 5, 9, 12, 9, 7, 4, 2, 0].iter().enumerate() {
            add(&mut x, i as f32 * step, tone(261.63 * 2f32.powf(*semis as f32 / 12.0)));
        }
        let h = hear(&x, long(&x), "idea");
        assert_eq!(h.kind, "Loop", "{h:?}");
        assert_eq!(h.key.as_deref(), Some("C major"));
        assert_eq!((h.bpm.unwrap().round(), h.bars), (100.0, Some(2)));
    }
}
