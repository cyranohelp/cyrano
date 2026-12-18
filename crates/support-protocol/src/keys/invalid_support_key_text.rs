use std::fmt;

/// A text that is not a support key's text form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidSupportKeyText;

impl fmt::Display for InvalidSupportKeyText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("not a support key: it starts with CyranoKey_ and 52 letters and digits follow")
    }
}

impl std::error::Error for InvalidSupportKeyText {}
