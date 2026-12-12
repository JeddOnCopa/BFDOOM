//! Presentation deadlines independent of the Brainfuck simulation clock.

use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeFps {
    Thirty,
    Sixty,
    Experimental120,
}

impl NativeFps {
    pub fn parse(value: Option<&str>) -> Result<Self, &'static str> {
        match value {
            Some("30") => Ok(Self::Thirty),
            Some("60") => Ok(Self::Sixty),
            Some("120") => Ok(Self::Experimental120),
            _ => Err("--fps requires 30, 60 or 120 (experimental)"),
        }
    }

    pub const fn hz(self) -> u64 {
        match self {
            Self::Thirty => 30,
            Self::Sixty => 60,
            Self::Experimental120 => 120,
        }
    }
}

pub struct FramePacer {
    start: Instant,
    fps: NativeFps,
    next_slot: u64,
}

impl FramePacer {
    pub fn new(start: Instant, fps: NativeFps) -> Self {
        Self {
            start,
            fps,
            next_slot: 0,
        }
    }

    /// Return the number of skipped deadlines if a new frame is due.
    /// Issue at most one frame after a stall, on the original time grid.
    pub fn poll(&mut self, now: Instant) -> Option<u64> {
        let elapsed = now.saturating_duration_since(self.start);
        let slot =
            elapsed.as_nanos() * u128::from(self.fps.hz()) / Duration::from_secs(1).as_nanos();
        let slot = u64::try_from(slot)
            .unwrap_or(u64::MAX - 1)
            .min(u64::MAX - 1);
        let skipped = slot.checked_sub(self.next_slot)?;
        self.next_slot = slot + 1;
        Some(skipped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_frequencies() {
        for fps in [30, 60, 120] {
            assert_eq!(NativeFps::parse(Some(&fps.to_string())).unwrap().hz(), fps);
        }
        for invalid in [None, Some("0"), Some("unlimited"), Some("144")] {
            assert!(NativeFps::parse(invalid).is_err());
        }
    }

    #[test]
    fn first_frame_and_exact_second_at_each_frequency() {
        let start = Instant::now();
        for fps in [
            NativeFps::Thirty,
            NativeFps::Sixty,
            NativeFps::Experimental120,
        ] {
            let mut pacer = FramePacer::new(start, fps);
            assert_eq!(pacer.poll(start), Some(0));
            assert_eq!(pacer.poll(start), None);
            assert_eq!(
                pacer.poll(start + Duration::from_nanos(999_999_999)),
                Some(fps.hz() - 2)
            );
            assert_eq!(pacer.poll(start + Duration::from_secs(1)), Some(0));
        }
    }

    #[test]
    fn a_stall_skips_deadlines_without_catchup_frames() {
        let start = Instant::now();
        let mut pacer = FramePacer::new(start, NativeFps::Sixty);
        assert_eq!(pacer.poll(start), Some(0));
        let stalled = start + Duration::from_millis(95);
        assert_eq!(pacer.poll(stalled), Some(4));
        assert_eq!(pacer.poll(stalled), None);
        assert_eq!(pacer.poll(start + Duration::from_millis(100)), Some(0));
    }
}
