use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_PER_DAY: u64 = 24 * 60 * 60;

/// The day on which a helper received their support key, in UTC: the window has no
/// time zones, and a day's error shows only around midnight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KeyReceivedDate {
    pub(crate) year: i64,
    /// From 1, January, to 12.
    pub(crate) month: u32,
    pub(crate) day: u32,
}

impl KeyReceivedDate {
    pub(crate) fn of(time: SystemTime) -> KeyReceivedDate {
        // A time before 1970 cannot come from the clock.
        let days = time.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() / SECONDS_PER_DAY;
        KeyReceivedDate::of_days_since_epoch(days as i64)
    }

    /// Howard Hinnant's `civil_from_days`, on the proleptic Gregorian
    /// calendar.
    fn of_days_since_epoch(days: i64) -> KeyReceivedDate {
        let shifted_days = days + 719_468;
        let era = shifted_days.div_euclid(146_097);
        let day_of_era = shifted_days.rem_euclid(146_097);
        let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * day_of_year + 2) / 153;
        let day = (day_of_year - (153 * shifted_month + 2) / 5 + 1) as u32;
        let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 } as u32;
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        KeyReceivedDate { year, month, day }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_epoch_is_the_first_of_january_1970() {
        // Exercise
        let key_received_date = KeyReceivedDate::of(UNIX_EPOCH);

        // Verify
        assert_eq!(key_received_date, KeyReceivedDate { year: 1970, month: 1, day: 1 });
    }

    #[test]
    fn a_time_in_december_2025_gives_its_day() {
        // Exercise
        let key_received_date = KeyReceivedDate::of(UNIX_EPOCH + Duration::from_secs(1_765_195_200));

        // Verify
        assert_eq!(key_received_date, KeyReceivedDate { year: 2025, month: 12, day: 8 });
    }

    #[test]
    fn the_leap_day_of_2024_is_the_twenty_ninth_of_february() {
        // Exercise
        let key_received_date = KeyReceivedDate::of(UNIX_EPOCH + Duration::from_secs(1_709_164_800));

        // Verify
        assert_eq!(key_received_date, KeyReceivedDate { year: 2024, month: 2, day: 29 });
    }
}
