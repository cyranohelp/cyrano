use std::time::{Duration, Instant, SystemTime};

/// How much further the wall clock must run than the monotonic clock
/// between two checks for the computer to have slept: far more than a
/// thread waits between two checks, or than the wall clock drifts.
const SLEEP_THRESHOLD: Duration = Duration::from_secs(10);

/// Notices that the computer slept since it last checked. `Instant` stops
/// while the computer sleeps, on macOS and on Linux, but the wall clock goes
/// on: after a sleep, the wall clock has run ahead. A wall clock set forward
/// looks the same, and costs no more than a needless check of the
/// connection.
pub(crate) struct SleepDetector {
    checked_at: Instant,
    wall_clock_checked_at: SystemTime,
}

impl SleepDetector {
    pub(crate) fn new() -> SleepDetector {
        SleepDetector { checked_at: Instant::now(), wall_clock_checked_at: SystemTime::now() }
    }

    /// Whether the computer slept since the last check.
    pub(crate) fn slept(&mut self) -> bool {
        self.slept_until(Instant::now(), SystemTime::now())
    }

    fn slept_until(&mut self, now: Instant, wall_clock_now: SystemTime) -> bool {
        let elapsed = now.saturating_duration_since(self.checked_at);
        // A wall clock set back has not slept.
        let wall_clock_elapsed = wall_clock_now.duration_since(self.wall_clock_checked_at).unwrap_or_default();
        self.checked_at = now;
        self.wall_clock_checked_at = wall_clock_now;
        wall_clock_elapsed.saturating_sub(elapsed) > SLEEP_THRESHOLD
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wall_clock_that_ran_a_minute_ahead_means_that_the_computer_slept() {
        // Setup SUT
        let checked_at = Instant::now();
        let wall_clock_checked_at = SystemTime::now();
        let mut sleep_detector = SleepDetector { checked_at, wall_clock_checked_at };

        // Exercise
        let slept = sleep_detector
            .slept_until(checked_at + Duration::from_millis(20), wall_clock_checked_at + Duration::from_secs(60));

        // Verify
        assert!(slept);
    }

    #[test]
    fn clocks_that_ran_together_mean_that_the_computer_did_not_sleep() {
        // Setup SUT
        let checked_at = Instant::now();
        let wall_clock_checked_at = SystemTime::now();
        let mut sleep_detector = SleepDetector { checked_at, wall_clock_checked_at };

        // Exercise
        let slept = sleep_detector
            .slept_until(checked_at + Duration::from_secs(60), wall_clock_checked_at + Duration::from_secs(60));

        // Verify
        assert!(!slept);
    }

    #[test]
    fn a_wall_clock_set_back_means_that_the_computer_did_not_sleep() {
        // Setup SUT
        let checked_at = Instant::now();
        let wall_clock_checked_at = SystemTime::now();
        let mut sleep_detector = SleepDetector { checked_at, wall_clock_checked_at };

        // Exercise
        let slept = sleep_detector
            .slept_until(checked_at + Duration::from_millis(20), wall_clock_checked_at - Duration::from_secs(60));

        // Verify
        assert!(!slept);
    }

    #[test]
    fn a_sleep_is_noticed_once() {
        // Setup SUT
        let checked_at = Instant::now();
        let wall_clock_checked_at = SystemTime::now();
        let mut sleep_detector = SleepDetector { checked_at, wall_clock_checked_at };
        sleep_detector
            .slept_until(checked_at + Duration::from_millis(20), wall_clock_checked_at + Duration::from_secs(60));

        // Exercise
        let slept_again = sleep_detector
            .slept_until(checked_at + Duration::from_millis(40), wall_clock_checked_at + Duration::from_secs(60));

        // Verify
        assert!(!slept_again);
    }
}
