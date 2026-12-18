use std::fmt;

/// A helper's or the user's name, as the panel, the settings window and the
/// support app show it: not blank, of at most
/// [`ShownName::MAXIMUM_CHARACTERS`] characters, and without control
/// characters, so that it always fits on one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownName(String);

impl ShownName {
    /// More than any name needs, so that a name always fits the panel.
    pub const MAXIMUM_CHARACTERS: usize = 64;

    /// The name that the user typed as `typed_name`: with a space for each
    /// control character, trimmed, and cut to its most characters; `None` if
    /// nothing is left.
    pub fn of_typed(typed_name: &str) -> Option<ShownName> {
        let printable_name: String =
            typed_name.chars().map(|character| if character.is_control() { ' ' } else { character }).collect();
        let shown_name: String = printable_name.trim().chars().take(ShownName::MAXIMUM_CHARACTERS).collect();
        let shown_name = shown_name.trim_end();
        (!shown_name.is_empty()).then(|| ShownName(shown_name.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ShownName {
    type Error = String;

    /// `name` as it is, or an error if it is not a name that can be shown,
    /// as one written by hand in the helpers file may not be.
    fn try_from(name: String) -> Result<ShownName, String> {
        if name.trim().is_empty()
            || name.chars().count() > ShownName::MAXIMUM_CHARACTERS
            || name.chars().any(char::is_control)
        {
            return Err(format!("the name «{name}» cannot be shown"));
        }
        Ok(ShownName(name))
    }
}

impl From<ShownName> for String {
    fn from(shown_name: ShownName) -> String {
        shown_name.0
    }
}

impl fmt::Display for ShownName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_name_is_trimmed() {
        // Exercise
        let shown_name = ShownName::of_typed("  Andrea \n");

        // Verify
        assert_eq!(shown_name.as_ref().map(ShownName::as_str), Some("Andrea"));
    }

    #[test]
    fn a_control_character_of_a_typed_name_becomes_a_space() {
        // Exercise
        let shown_name = ShownName::of_typed("Anna\tMaria");

        // Verify
        assert_eq!(shown_name.as_ref().map(ShownName::as_str), Some("Anna Maria"));
    }

    #[test]
    fn a_blank_typed_name_is_none() {
        // Exercise and verify
        assert_eq!(ShownName::of_typed(" \t "), None);
    }

    #[test]
    fn a_long_typed_name_is_cut_to_64_characters() {
        // Exercise
        let shown_name = ShownName::of_typed(&"è".repeat(70));

        // Verify
        assert_eq!(shown_name.map(String::from), Some("è".repeat(64)));
    }

    #[test]
    fn a_name_of_64_characters_is_kept_as_it_is() {
        // Exercise
        let shown_name = ShownName::try_from("è".repeat(64));

        // Verify
        assert_eq!(shown_name.map(String::from), Ok("è".repeat(64)));
    }

    #[test]
    fn a_name_of_65_characters_is_refused() {
        // Exercise
        let shown_name = ShownName::try_from("è".repeat(65));

        // Verify
        assert!(shown_name.is_err());
    }

    #[test]
    fn a_blank_name_is_refused() {
        // Exercise
        let shown_name = ShownName::try_from("  ".to_string());

        // Verify
        assert!(shown_name.is_err());
    }

    #[test]
    fn a_name_with_a_control_character_is_refused() {
        // Exercise
        let shown_name = ShownName::try_from("Andrea\n".to_string());

        // Verify
        assert!(shown_name.is_err());
    }
}
