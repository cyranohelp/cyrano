use std::time::Duration;

use serde::{Deserialize, Serialize};

const SECONDS_PER_DAY: u64 = 24 * 60 * 60;

/// For how long the memory keeps each AI support session's memory record,
/// the settings window's "Ricorda per": written in the file as
/// `memory_days`, a number of days.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "u32", into = "u32")]
pub enum MemoryPeriod {
    /// 0 days: the memory is off, and keeps nothing.
    Never,
    OneDay,
    #[default]
    SevenDays,
    ThirtyDays,
}

impl MemoryPeriod {
    /// In the settings window's order.
    pub const ALL: [MemoryPeriod; 4] =
        [MemoryPeriod::OneDay, MemoryPeriod::SevenDays, MemoryPeriod::ThirtyDays, MemoryPeriod::Never];

    /// How long the memory keeps a memory record: none when it is off.
    pub fn duration(self) -> Option<Duration> {
        let days = u32::from(self);
        (days > 0).then(|| Duration::from_secs(u64::from(days) * SECONDS_PER_DAY))
    }
}

impl From<MemoryPeriod> for u32 {
    fn from(memory_period: MemoryPeriod) -> u32 {
        match memory_period {
            MemoryPeriod::Never => 0,
            MemoryPeriod::OneDay => 1,
            MemoryPeriod::SevenDays => 7,
            MemoryPeriod::ThirtyDays => 30,
        }
    }
}

impl TryFrom<u32> for MemoryPeriod {
    type Error = String;

    fn try_from(days: u32) -> Result<MemoryPeriod, String> {
        match days {
            0 => Ok(MemoryPeriod::Never),
            1 => Ok(MemoryPeriod::OneDay),
            7 => Ok(MemoryPeriod::SevenDays),
            30 => Ok(MemoryPeriod::ThirtyDays),
            other_days => Err(format!("memory_days is {other_days}: it must be 0, 1, 7 or 30")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_days_last_a_week() {
        // Exercise and verify
        assert_eq!(MemoryPeriod::SevenDays.duration(), Some(Duration::from_secs(7 * 24 * 60 * 60)));
    }

    #[test]
    fn never_keeps_nothing() {
        // Exercise and verify
        assert_eq!(MemoryPeriod::Never.duration(), None);
    }

    #[test]
    fn a_number_of_days_that_is_not_a_choice_is_refused() {
        // Exercise and verify
        assert!(MemoryPeriod::try_from(90).is_err());
    }
}
