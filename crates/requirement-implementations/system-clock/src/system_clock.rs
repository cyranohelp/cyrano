use std::time::Duration;

use cyrano_ai_support_session::Clock;

/// The system's monotonic clock that goes on while the computer sleeps:
/// Rust's `Instant` stops there on macOS, and a wait of the AI support
/// session that spans a sleep, as a day before the update offer comes back
/// after "Later", would last as long as the computer is awake.
#[cfg(target_os = "macos")]
const CLOCK_ID: libc::clockid_t = libc::CLOCK_MONOTONIC;
#[cfg(target_os = "linux")]
const CLOCK_ID: libc::clockid_t = libc::CLOCK_BOOTTIME;

/// The system's monotonic clock, measured from the clock's creation,
/// including the time the computer sleeps.
pub struct SystemClock {
    origin: Duration,
}

impl SystemClock {
    pub fn new() -> Self {
        SystemClock { origin: since_boot() }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        since_boot().saturating_sub(self.origin)
    }
}

/// The time of `CLOCK_ID`, from some point before the desktop app started.
#[cfg(unix)]
fn since_boot() -> Duration {
    let mut timespec = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: a valid clock and a timespec to write to; it fails only for an
    // invalid clock, which CLOCK_ID is not.
    unsafe { libc::clock_gettime(CLOCK_ID, &mut timespec) };
    Duration::new(timespec.tv_sec.unsigned_abs(), timespec.tv_nsec.unsigned_abs() as u32)
}

/// Windows's interrupt time, which counts the time the computer sleeps or
/// hibernates, unlike its unbiased interrupt time, from the start of the
/// computer, in units of 100 nanoseconds.
#[cfg(windows)]
fn since_boot() -> Duration {
    use windows_sys::Win32::System::WindowsProgramming::QueryInterruptTimePrecise;

    let mut interrupt_time = 0;
    // SAFETY: a valid place to write the time to; the call cannot fail.
    unsafe { QueryInterruptTimePrecise(&mut interrupt_time) };
    Duration::from_nanos(interrupt_time.saturating_mul(100))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_moves_forward() {
        // Setup SUT
        let system_clock = SystemClock::new();
        let before = system_clock.now();

        // Exercise
        std::thread::sleep(Duration::from_millis(20));
        let after = system_clock.now();

        // Verify
        assert!(after >= before + Duration::from_millis(20), "{before:?} then {after:?}");
    }
}
