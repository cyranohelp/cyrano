use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// The three digits that the relay server allocates to the desktop app for
/// pairing, which start the pairing code. They travel as a string of three
/// digits, such as `"007"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Nameplate(u16);

impl Nameplate {
    /// How many nameplates a relay server can have open at once.
    pub const COUNT: u16 = 1000;

    /// How long the relay server keeps a nameplate open.
    pub const LIFETIME: Duration = Duration::from_secs(10 * 60);

    /// `None` above 999.
    pub fn new(number: u16) -> Option<Self> {
        (number < Self::COUNT).then_some(Self(number))
    }

    /// Parses three digits.
    pub fn from_text(text: &str) -> Option<Self> {
        match text.as_bytes() {
            &[hundreds @ b'0'..=b'9', tens @ b'0'..=b'9', units @ b'0'..=b'9'] => {
                Some(Self(u16::from(hundreds - b'0') * 100 + u16::from(tens - b'0') * 10 + u16::from(units - b'0')))
            }
            _ => None,
        }
    }
}

impl fmt::Display for Nameplate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:03}", self.0)
    }
}

impl TryFrom<String> for Nameplate {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::from_text(&text).ok_or("a nameplate is three digits")
    }
}

impl From<Nameplate> for String {
    fn from(nameplate: Nameplate) -> Self {
        nameplate.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nameplate_below_100_has_leading_zeros() {
        // Exercise and verify
        assert_eq!(Nameplate::new(7).unwrap().to_string(), "007");
    }

    #[test]
    fn a_nameplate_above_999_is_refused() {
        // Exercise and verify
        assert_eq!(Nameplate::new(1000), None);
    }

    #[test]
    fn a_nameplate_of_two_digits_is_refused() {
        // Exercise and verify
        assert_eq!(Nameplate::from_text("42"), None);
    }

    #[test]
    fn a_nameplate_of_four_digits_is_refused() {
        // Exercise and verify
        assert_eq!(Nameplate::from_text("1234"), None);
    }

    #[test]
    fn parsing_gives_back_the_nameplate() {
        // Exercise and verify
        assert_eq!(Nameplate::from_text("042"), Nameplate::new(42));
    }
}
