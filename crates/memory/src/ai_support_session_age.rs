use std::time::Duration;

const SECONDS_PER_MINUTE: u64 = 60;
const MINUTES_PER_HOUR: u64 = 60;
const HOURS_PER_DAY: u64 = 24;

/// How long ago an AI support session started, as people say it: in
/// minutes within the hour, in hours within the day, yesterday within two
/// days, and in days after. The guidance model reads it in English, and the
/// settings window shows it in the user's language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiSupportSessionAge {
    /// Less than a minute ago.
    JustNow,
    /// From 1 to 59.
    Minutes(u64),
    /// From 1 to 23.
    Hours(u64),
    /// From 24 to 47 hours ago.
    Yesterday,
    /// From 2.
    Days(u64),
}

impl AiSupportSessionAge {
    pub fn of(elapsed: Duration) -> AiSupportSessionAge {
        let minutes = elapsed.as_secs() / SECONDS_PER_MINUTE;
        let hours = minutes / MINUTES_PER_HOUR;
        let days = hours / HOURS_PER_DAY;
        match (minutes, hours, days) {
            (0, _, _) => AiSupportSessionAge::JustNow,
            (minutes, 0, _) => AiSupportSessionAge::Minutes(minutes),
            (_, hours, 0) => AiSupportSessionAge::Hours(hours),
            (_, _, 1) => AiSupportSessionAge::Yesterday,
            (_, _, days) => AiSupportSessionAge::Days(days),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_a_minute_ago_is_just_now() {
        // Exercise and verify
        assert_eq!(AiSupportSessionAge::of(Duration::from_secs(30)), AiSupportSessionAge::JustNow);
    }

    #[test]
    fn forty_minutes_ago_is_in_minutes() {
        // Exercise and verify
        assert_eq!(AiSupportSessionAge::of(Duration::from_secs(40 * 60 + 59)), AiSupportSessionAge::Minutes(40));
    }

    #[test]
    fn three_hours_ago_is_in_hours() {
        // Exercise and verify
        assert_eq!(AiSupportSessionAge::of(Duration::from_secs(3 * 60 * 60 + 120)), AiSupportSessionAge::Hours(3));
    }

    #[test]
    fn a_day_and_a_half_ago_is_yesterday() {
        // Exercise and verify
        assert_eq!(AiSupportSessionAge::of(Duration::from_secs(36 * 60 * 60)), AiSupportSessionAge::Yesterday);
    }

    #[test]
    fn five_days_ago_is_in_days() {
        // Exercise and verify
        assert_eq!(AiSupportSessionAge::of(Duration::from_secs(5 * 24 * 60 * 60 + 60)), AiSupportSessionAge::Days(5));
    }
}
