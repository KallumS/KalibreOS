//! How long sound really takes, out of the computer and back in by a cable.
//!
//! Bursts of quiet hiss are played, and two things recorded side by side by
//! one recorder: the hiss as it was sent, and what comes in from the cable.
//! Both are on the engine's one clock, so how far the second is behind the
//! first is the whole delay, to the sample: buffers, driver, USB, converters.
//! If the computer stumbles both move together, and it's still right.

use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use kos_bus::{Fault, Result};

const BURST: usize = 4096;
const TIMES: usize = 5;
/// A tenth of full: heard easily by a computer, and not a shock to a person.
const LEVEL: f32 = 0.1;
/// How alike what came back has to be, from 0 to 1. Other sounds score near 0.
const ALIKE: f64 = 0.4;

pub const PLAYER: &str = "kalibre-measure-out";
pub const RECORDER: &str = "kalibre-measure-in";

/// From one burst to the next, and the longest delay looked for.
fn spacing(rate: u32) -> usize {
    rate as usize / 2
}
fn longest(rate: u32) -> usize {
    rate as usize * 2 / 5
}

/// What's played: a second to get joined up in, the bursts, and time for the last to come back.
pub fn hiss(rate: u32) -> Vec<f32> {
    let lead = rate as usize;
    let mut all = vec![0.0; lead + spacing(rate) * (TIMES + 1)];
    let mut x = 0x9E37_79B9_u32;
    for n in 0..TIMES {
        for s in &mut all[lead + n * spacing(rate)..][..BURST] {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            *s = (x as f32 / u32::MAX as f32 * 2.0 - 1.0) * LEVEL;
        }
    }
    all
}

/// How many samples `back` is behind `sent`.
pub fn behind(sent: &[f32], back: &[f32], rate: u32) -> Result<usize> {
    let start = sent.iter().position(|s| *s != 0.0).ok_or("The test sound didn’t play. Try again.")?;
    let mut found = vec![];
    for n in 0..TIMES {
        let at = start + n * spacing(rate);
        if at + BURST + longest(rate) > sent.len().min(back.len()) {
            break;
        }
        found.extend(one(&sent[at..at + BURST], &back[at..at + BURST + longest(rate)]));
    }
    if found.is_empty() {
        return Err("Nothing came back. Check that the cable goes from the output to the input chosen here, that the output isn’t muted, that the input’s gain is up a little, and that nothing else is playing. Then try again.".into());
    }
    found.sort_unstable();
    let middle = found[found.len() / 2];
    if found.iter().filter(|f| f.abs_diff(middle) <= 2).count() < 3 {
        return Err("The delay wasn’t the same twice, so it isn’t shown. Choose a larger buffer, then try again.".into());
    }
    Ok(middle)
}

/// Where in `back` this burst is, if it's there.
fn one(burst: &[f32], back: &[f32]) -> Option<usize> {
    let power = |s: &[f32]| s.iter().map(|x| f64::from(*x).powi(2)).sum::<f64>();
    let sent = power(burst);
    // Quieter than any cable: a hundred-thousandth of full.
    let least = BURST as f64 * 1e-10;
    let mut heard = power(&back[..BURST]);
    let (mut best, mut at) = (0.0, 0);
    for lag in 0..=back.len() - BURST {
        if lag > 0 {
            heard += f64::from(back[lag + BURST - 1]).powi(2) - f64::from(back[lag - 1]).powi(2);
        }
        if heard < least {
            continue;
        }
        let same: f64 = burst.iter().zip(&back[lag..]).map(|(a, b)| f64::from(a * b)).sum();
        // Some interfaces turn sound upside down: that's still it.
        let alike = same.abs() / (sent * heard).sqrt();
        if alike > best {
            (best, at) = (alike, lag);
        }
    }
    (best >= ALIKE).then_some(at)
}

/// A program that's stopped when it's no longer wanted, whatever happened.
struct Going(Child);
impl Drop for Going {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn go(program: &str, name: &str, rate: u32, channels: &str, file: &Path) -> Result<Going> {
    // Joined to nothing by itself, and at full level whatever was chosen for it before.
    let props = format!("{{ node.name={name} state.restore-props=false state.restore-target=false }}");
    Command::new(program)
        .args(["--target", "0", "--raw", "--format", "f32", "--rate", &rate.to_string(), "--channels", channels, "-P", &props])
        .arg(file)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(Going)
        .map_err(|e| Fault(format!("The delay couldn’t be measured: {program} didn’t start ({e}).")))
}

/// Plays and records, once `join` has joined the two up. `folder` is in memory.
pub fn run(folder: &Path, rate: u32, join: impl FnOnce() -> Result<()>) -> Result<usize> {
    let (out, back) = (folder.join("measure-out.raw"), folder.join("measure-in.raw"));
    let done = (|| -> Result<usize> {
        let hiss = hiss(rate);
        std::fs::write(&out, hiss.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<u8>>())?;
        let recorder = go("pw-record", RECORDER, rate, "2", &back)?;
        let mut player = go("pw-play", PLAYER, rate, "1", &out)?;
        join()?;
        let until = Instant::now() + Duration::from_secs(hiss.len() as u64 / u64::from(rate) + 6);
        while player.0.try_wait()?.is_none() {
            if Instant::now() > until {
                return Err("The test sound didn’t finish. Is the output plugged in? Try again.".into());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        drop(recorder);
        let all: Vec<f32> = std::fs::read(&back)?.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        let side = |n: usize| all.chunks_exact(2).map(|f| f[n]).collect::<Vec<f32>>();
        behind(&side(0), &side(1), rate)
    })();
    // What the input heard isn't kept.
    let _ = std::fs::remove_file(&out);
    let _ = std::fs::remove_file(&back);
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cable: later, quieter, upside down, and with some noise of its own.
    fn cable(sent: &[f32], late: usize, level: f32, noise: f32) -> Vec<f32> {
        let mut x = 7_u32;
        (0..sent.len())
            .map(|i| {
                x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let own = (x >> 8) as f32 / (1 << 24) as f32 * 2.0 - 1.0;
                i.checked_sub(late).map_or(0.0, |i| -sent[i] * level) + own * noise
            })
            .collect()
    }

    #[test]
    fn finds_the_delay_to_the_sample() {
        let sent = hiss(48000);
        assert_eq!(behind(&sent, &cable(&sent, 317, 0.05, 0.001), 48000).unwrap(), 317);
        assert_eq!(behind(&sent, &sent, 48000).unwrap(), 0);
        // Joined up late, when the first burst had already gone.
        let late = &sent[48000 + 30000..];
        assert_eq!(behind(late, &cable(late, 4801, 0.5, 0.001), 48000).unwrap(), 4801);
    }

    #[test]
    fn says_so_rather_than_guess() {
        let sent = hiss(48000);
        let nothing = vec![0.0; sent.len()];
        assert!(behind(&sent, &nothing, 48000).unwrap_err().0.contains("Nothing came back"));
        assert!(behind(&sent, &cable(&nothing, 0, 0.0, 0.2), 48000).unwrap_err().0.contains("Nothing came back"));
        assert!(behind(&nothing, &nothing, 48000).unwrap_err().0.contains("didn’t play"));
        assert!(behind(&sent[..1000], &sent[..1000], 48000).is_err());
        // Each burst later than the last.
        let mut moving = nothing.clone();
        for n in 0..TIMES {
            let at = 48000 + n * spacing(48000);
            moving[at + n * 100..][..BURST].copy_from_slice(&sent[at..at + BURST]);
        }
        assert!(behind(&sent, &moving, 48000).unwrap_err().0.contains("wasn’t the same twice"));
    }

    #[test]
    fn its_never_loud() {
        assert!(hiss(44100).iter().all(|s| s.abs() <= LEVEL));
        assert_eq!(hiss(44100)[..44100], vec![0.0; 44100][..]);
    }
}
