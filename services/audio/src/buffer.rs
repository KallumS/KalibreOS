//! The buffer, kept as small as this computer can manage.
//!
//! It starts at 64 samples. When blocks come late it doubles at once; a glitch
//! is worse than a millisecond. After ten quiet minutes it tries the size
//! below, unless that size has already failed today: it doesn't hunt.

use std::time::{Duration, Instant};

pub const SIZES: [u32; 7] = [16, 32, 64, 128, 256, 512, 1024];
pub const FIRST: u32 = 64;
/// A late block or two when an app starts isn't the buffer's fault.
const FORGIVEN: u64 = 2;
const QUIET: Duration = Duration::from_secs(600);
/// The person chose the smallest it goes to by itself; 16 and 32 are theirs to pick.
const SMALLEST: u32 = 64;

pub struct Buffer {
    size: u32,
    auto: bool,
    failed: u32, // the largest size that wasn't enough
    late: u64,
    since: Option<Instant>, // playing without trouble since
}

impl Buffer {
    pub fn new(size: u32, auto: bool) -> Buffer {
        let size = if auto { size.max(SMALLEST) } else { size };
        Buffer { size, auto, failed: 0, late: 0, since: None }
    }
    pub fn size(&self) -> u32 {
        self.size
    }

    /// Told once a second how many new blocks were late. Gives the new size
    /// when it should change.
    pub fn heard(&mut self, late: u64, playing: bool, now: Instant) -> Option<u32> {
        if !self.auto || !playing {
            self.since = None;
            self.late = 0;
            return None;
        }
        if late > 0 {
            self.since = Some(now);
            self.late += late;
            if self.late <= FORGIVEN || self.size == SIZES[SIZES.len() - 1] {
                return None;
            }
            self.failed = self.failed.max(self.size);
            self.size *= 2;
            self.late = 0;
            return Some(self.size);
        }
        let since = *self.since.get_or_insert(now);
        if now.duration_since(since) < QUIET {
            return None;
        }
        self.since = Some(now);
        self.late = 0;
        let below = self.size / 2;
        if below < SMALLEST || below <= self.failed {
            return None;
        }
        self.size = below;
        Some(below)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_at_once_and_shrinks_only_when_it_could_work() {
        let t = Instant::now();
        let after = |s| t + Duration::from_secs(s);
        let mut b = Buffer::new(64, true);
        assert_eq!(b.heard(2, true, after(1)), None); // forgiven
        assert_eq!(b.heard(1, true, after(2)), Some(128));
        assert_eq!(b.heard(0, true, after(3)), None);
        // 64 failed: never tried again.
        assert_eq!(b.heard(0, true, after(700)), None);
        assert_eq!(b.heard(0, true, after(1400)), None);

        // From 512, which nothing showed was needed, it comes down a step at a time.
        let mut b = Buffer::new(512, true);
        assert_eq!(b.heard(0, true, after(0)), None);
        assert_eq!(b.heard(0, true, after(601)), Some(256));
        assert_eq!(b.heard(0, true, after(700)), None);
        assert_eq!(b.heard(0, true, after(1202)), Some(128));
        // Silence isn't proof.
        assert_eq!(b.heard(0, false, after(1300)), None);
        assert_eq!(b.heard(0, true, after(1900)), None);
    }

    #[test]
    fn a_size_the_person_chose_stays() {
        let mut b = Buffer::new(16, false);
        assert_eq!(b.heard(500, true, Instant::now()), None);
        assert_eq!(b.size(), 16);
        let mut b = Buffer::new(1024, true);
        assert_eq!(b.heard(500, true, Instant::now()), None);
    }
}
