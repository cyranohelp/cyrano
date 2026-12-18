use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The name that the user gave themself in the desktop app, which their
/// helpers see: what pairing gives the support app, and what each `open`
/// shows. Trimmed, with between 1 and [`UserName::MAXIMUM_CHARACTERS`]
/// characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserName(String);

impl UserName {
    /// As the desktop app's helpers' names: always fits a line of the
    /// support app.
    pub const MAXIMUM_CHARACTERS: usize = 64;

    /// `name`, trimmed: an error, which says why, when that is empty or too
    /// long.
    pub fn parse(name: &str) -> Result<UserName, String> {
        let trimmed = name.trim();
        if trimmed.is_empty() || trimmed.chars().count() > UserName::MAXIMUM_CHARACTERS {
            return Err(format!("a user name has between 1 and {} characters", UserName::MAXIMUM_CHARACTERS));
        }
        Ok(UserName(trimmed.to_owned()))
    }
}

impl fmt::Display for UserName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Serialize for UserName {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for UserName {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        UserName::parse(&name).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_trimmed() {
        // Exercise
        let user_name = UserName::parse("  Goda \n");

        // Verify
        assert_eq!(user_name.map(|user_name| user_name.to_string()), Ok("Goda".to_owned()));
    }

    #[test]
    fn a_blank_name_is_refused() {
        // Exercise and verify
        assert!(UserName::parse("   ").is_err());
    }

    #[test]
    fn a_name_of_65_characters_is_refused() {
        // Exercise and verify
        assert!(UserName::parse(&"ė".repeat(65)).is_err());
    }

    #[test]
    fn a_name_of_64_characters_is_accepted() {
        // Exercise and verify
        assert!(UserName::parse(&"ė".repeat(64)).is_ok());
    }
}
