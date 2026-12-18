use std::fmt;

use crate::Nameplate;
use crate::random_bytes::random_bytes;

/// The nameplate's digits, which start the pairing code.
const NAMEPLATE_LENGTH: usize = 3;
/// The password's digits, which follow the nameplate's.
const PASSWORD_LENGTH: usize = 6;

/// The nine digits that the desktop app shows and a helper types into the
/// support app: the three of the nameplate that the relay server allocated,
/// then six random ones, CPace's password. It shows as `123 456 789`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PairingCode {
    nameplate: Nameplate,
    password: [u8; PASSWORD_LENGTH],
}

impl PairingCode {
    /// Draws the six digits of the password after `nameplate`.
    pub(crate) fn draw(nameplate: Nameplate) -> Self {
        // Below 4 294 000 000, a multiple of 1 000 000, every six digits are
        // as likely.
        let number = loop {
            let candidate = u32::from_be_bytes(random_bytes());
            if candidate < 4_294_000_000 {
                break candidate % 1_000_000;
            }
        };
        let mut password = [0; PASSWORD_LENGTH];
        for (index, digit) in format!("{number:06}").bytes().enumerate() {
            password[index] = digit;
        }
        Self { nameplate, password }
    }

    /// Parses nine digits, ignoring whitespace among them, as a person types
    /// them.
    pub fn parse(text: &str) -> Option<Self> {
        let digits: Vec<u8> = text.bytes().filter(|byte| !byte.is_ascii_whitespace()).collect();
        if digits.len() != NAMEPLATE_LENGTH + PASSWORD_LENGTH || !digits.iter().all(u8::is_ascii_digit) {
            return None;
        }
        let nameplate = Nameplate::from_text(std::str::from_utf8(&digits[..NAMEPLATE_LENGTH]).ok()?)?;
        let password = digits[NAMEPLATE_LENGTH..].try_into().ok()?;
        Some(Self { nameplate, password })
    }

    pub fn nameplate(&self) -> Nameplate {
        self.nameplate
    }

    /// CPace's password: the last six digits, in ASCII.
    pub(crate) fn password(&self) -> &[u8; PASSWORD_LENGTH] {
        &self.password
    }
}

/// The nine digits in three groups of three.
impl fmt::Display for PairingCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let digits = format!("{}{}", self.nameplate, String::from_utf8_lossy(&self.password));
        write!(formatter, "{} {} {}", &digits[..3], &digits[3..6], &digits[6..])
    }
}

/// Never prints the password, which would end up in logs.
impl fmt::Debug for PairingCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "PairingCode({} ......)", self.nameplate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pairing_code_shows_in_three_groups_of_three() {
        // Setup SUT
        let pairing_code = PairingCode::parse("123456789").unwrap();

        // Exercise and verify
        assert_eq!(pairing_code.to_string(), "123 456 789");
    }

    #[test]
    fn parsing_splits_the_nameplate_from_the_password() {
        // Exercise
        let pairing_code = PairingCode::parse(" 00 7 123 456 ").unwrap();

        // Verify
        assert_eq!((pairing_code.nameplate(), pairing_code.password()), (Nameplate::new(7).unwrap(), b"123456"));
    }

    #[test]
    fn parsing_refuses_eight_digits() {
        // Exercise and verify
        assert_eq!(PairingCode::parse("12345678"), None);
    }

    #[test]
    fn parsing_refuses_ten_digits() {
        // Exercise and verify
        assert_eq!(PairingCode::parse("1234567890"), None);
    }

    #[test]
    fn parsing_refuses_a_letter() {
        // Exercise and verify
        assert_eq!(PairingCode::parse("12345678a"), None);
    }

    #[test]
    fn a_drawn_code_parses_back_from_its_text() {
        // Setup SUT
        let pairing_code = PairingCode::draw(Nameplate::new(42).unwrap());

        // Exercise
        let parsed = PairingCode::parse(&pairing_code.to_string());

        // Verify
        assert_eq!(parsed, Some(pairing_code));
    }
}
