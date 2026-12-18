use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

/// What identifies a helper in the desktop app: 16 random bytes, drawn
/// when the user adds them, written in base64url without padding,
/// in the helpers file and in the keychain's account of their support
/// key.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HelperId([u8; 16]);

impl HelperId {
    pub fn generate() -> Result<HelperId, String> {
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes).map_err(|error| format!("no randomness for a helper's ID: {error}"))?;
        Ok(HelperId(bytes))
    }

    /// The ID of `text`, its base64url: none if it is not one.
    pub fn from_text(text: &str) -> Option<HelperId> {
        let bytes = URL_SAFE_NO_PAD.decode(text).ok()?;
        bytes.try_into().ok().map(HelperId)
    }
}

impl fmt::Display for HelperId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&URL_SAFE_NO_PAD.encode(self.0))
    }
}

impl fmt::Debug for HelperId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "HelperId({self})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_read_back_from_its_text_is_identical() {
        // Setup SUT
        let helper_id = HelperId::generate().unwrap();

        // Exercise
        let read_helper_id = HelperId::from_text(&helper_id.to_string());

        // Verify
        assert_eq!(read_helper_id, Some(helper_id));
    }

    #[test]
    fn a_text_of_another_length_is_no_id() {
        // Exercise and verify
        assert_eq!(HelperId::from_text("AAAA"), None);
    }
}
