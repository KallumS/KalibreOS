//! A MIDI file's notes, for its picture in the Explorer.

use serde_json::{json, Value};

struct Bytes<'a>(&'a [u8], usize);
impl Bytes<'_> {
    fn one(&mut self) -> Option<u8> {
        self.1 += 1;
        self.0.get(self.1 - 1).copied()
    }
    fn number(&mut self, n: usize) -> Option<u32> {
        (0..n).try_fold(0u32, |a, _| Some(a << 8 | self.one()? as u32))
    }
    /// MIDI's own way of writing lengths: seven bits a byte.
    fn length(&mut self) -> Option<u32> {
        let mut v = 0u32;
        for _ in 0..4 {
            let b = self.one()?;
            v = v << 7 | (b & 0x7f) as u32;
            if b < 0x80 {
                return Some(v);
            }
        }
        None
    }
}

/// {"beats", "bpm", "notes": [[start, length, pitch, velocity], …]}, in beats.
pub fn notes(file: &[u8]) -> Option<Value> {
    let mut b = Bytes(file, 0);
    if file.get(..4)? != b"MThd" {
        return None;
    }
    b.1 = 8;
    b.number(2)?;
    let tracks = b.number(2)?;
    let ticks = b.number(2)?;
    if ticks == 0 || ticks & 0x8000 != 0 {
        return None; // film time: no beats to draw against
    }
    let (mut out, mut bpm, mut last) = (vec![], None, 0.0f64);
    for _ in 0..tracks {
        if b.number(4) != Some(0x4d54726b) {
            break;
        }
        let long = b.number(4)? as usize;
        let mut t = Bytes(file.get(b.1..(b.1 + long).min(file.len()))?, 0);
        b.1 += long;
        let mut held: Vec<(u8, u8, f64, u8)> = vec![];
        let (mut now, mut status) = (0u64, 0u8);
        while let Some(d) = t.length() {
            now += d as u64;
            let at = now as f64 / ticks as f64;
            let Some(mut x) = t.one() else { break };
            if x >= 0x80 {
                if x < 0xf0 {
                    status = x;
                }
            } else {
                t.1 -= 1;
                x = status;
            }
            match x {
                0xff => {
                    let kind = t.one().unwrap_or(0);
                    let n = t.length().unwrap_or(0) as usize;
                    if kind == 0x51 && n == 3 && bpm.is_none() {
                        bpm = Bytes(t.0, t.1).number(3).filter(|v| *v > 0).map(|v| (60_000_000.0 / v as f64 * 10.0).round() / 10.0);
                    }
                    t.1 += n;
                }
                0xf0 | 0xf7 => t.1 += t.length().unwrap_or(0) as usize,
                0x80..=0x9f => {
                    let (Some(pitch), Some(vel)) = (t.one(), t.one()) else { break };
                    let ch = x & 15;
                    if let Some(i) = held.iter().position(|h| h.0 == ch && h.1 == pitch) {
                        let h = held.remove(i);
                        out.push(json!([h.2, at - h.2, pitch, h.3]));
                        last = last.max(at);
                    }
                    if x >= 0x90 && vel > 0 {
                        held.push((ch, pitch, at, vel));
                    }
                }
                0xc0..=0xdf => t.1 += 1,
                0xa0..=0xef => t.1 += 2,
                _ => break,
            }
            if out.len() > 20000 {
                break;
            }
        }
    }
    Some(json!({"beats": last, "bpm": bpm.unwrap_or(120.0), "notes": out}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_notes_and_survives_rubbish() {
        // One quarter-note C at 100 BPM, then an E by running status.
        let track = [0, 0xff, 0x51, 3, 0x09, 0x27, 0xc0, 0, 0x90, 60, 100, 96, 60, 0, 0, 64, 90, 48, 64, 0, 0, 0xff, 0x2f, 0];
        let mut f = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk\0\0\0".to_vec();
        f.push(track.len() as u8);
        f.extend(track);
        assert_eq!(notes(&f).unwrap(), json!({"beats": 1.5, "bpm": 100.0, "notes": [[0.0, 1.0, 60, 100], [1.0, 0.5, 64, 90]]}));
        for cut in 0..f.len() {
            let _ = notes(&f[..cut]);
        }
        for i in 0..f.len() {
            let mut g = f.clone();
            g[i] ^= 0xff;
            let _ = notes(&g);
        }
    }
}
