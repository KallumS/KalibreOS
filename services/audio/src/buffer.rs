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
const SETTLE: Duration = Duration::from_secs(3);
const QUIET: Duration = Duration::from_secs(600);
/// The person chose the smallest it goes to by itself; 16 and 32 are theirs to pick.
const SMALLEST: u32 = 64;

pub struct Buffer {
    size: u32,
    auto: bool,
    failed: u32, // the largest size that wasn't enough
    late: u64,
    since: Option<Instant>, // playing without trouble since
    changed: Option<Instant>,
}

impl Buffer {
    pub fn new(size: u32, auto: bool) -> Buffer {
        // One step below last time's: a bad day isn't kept, nor started again from nothing.
        let size = if auto { (size / 2).max(SMALLEST) } else { size };
        Buffer { size, auto, failed: 0, late: 0, since: None, changed: None }
    }
    /// The very size it was: this service started again in the middle of a take.
    pub fn as_it_was(size: u32, auto: bool) -> Buffer {
        Buffer { size, ..Buffer::new(size, auto) }
    }
    pub fn size(&self) -> u32 {
        self.size
    }
    /// The devices are starting again, for this size or a new rate.
    pub fn settle(&mut self, now: Instant) {
        self.late = 0;
        self.since = None;
        self.changed = Some(now);
    }
    /// The engine didn't take the new size.
    pub fn stay_at(&mut self, size: u32, now: Instant) {
        self.size = size;
        self.settle(now);
    }

    /// Told once a second how many new blocks were late. Gives the new size
    /// when it should change.
    pub fn heard(&mut self, late: u64, playing: bool, now: Instant) -> Option<u32> {
        if !self.auto || !playing {
            self.since = None;
            self.late = 0;
            return None;
        }
        // Changing the buffer restarts the devices; what's late then isn't the size's fault.
        if self.changed.is_some_and(|at| now.duration_since(at) < SETTLE) {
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
            self.changed = Some(now);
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
        self.changed = Some(now);
        Some(below)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_change_itself_isnt_counted_against_the_new_size() {
        let t = Instant::now();
        let after = |s| t + Duration::from_secs(s);
        let mut b = Buffer::new(64, true);
        assert_eq!(b.heard(3, true, after(1)), Some(128));
        assert_eq!(b.heard(9, true, after(2)), None); // devices restarting
        assert_eq!(b.heard(0, true, after(5)), None);
        assert_eq!(b.heard(3, true, after(6)), Some(256));
    }

    #[test]
    fn a_size_the_engine_refused_isnt_the_size() {
        let t = Instant::now();
        let after = |s| t + Duration::from_secs(s);
        let mut b = Buffer::new(64, true);
        assert_eq!(b.heard(3, true, after(1)), Some(128));
        b.stay_at(64, after(1));
        assert_eq!(b.size(), 64);
        assert_eq!(b.heard(3, true, after(5)), Some(128)); // and it's asked for again
        // A new rate restarts the devices as a new size does.
        b.settle(after(20));
        assert_eq!(b.heard(50, true, after(21)), None);
    }

    #[test]
    fn a_bad_day_isnt_kept() {
        assert_eq!(Buffer::as_it_was(1024, true).size(), 1024);
        assert_eq!(Buffer::new(1024, true).size(), 512);
        assert_eq!(Buffer::new(64, true).size(), 64);
        assert_eq!(Buffer::new(32, false).size(), 32);
    }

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
        let mut b = Buffer::new(1024, true);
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
        // Nothing is larger than the largest.
        let mut b = Buffer::new(2048, true);
        assert_eq!(b.heard(500, true, Instant::now()), None);
    }
}
