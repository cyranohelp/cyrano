use std::fmt;

/// Why a cast of the primary display failed: the user, who can fix the first
/// two in the portal's dialog, or anything else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScreenCastFailure {
    /// The user cancelled the "Share Screen" dialog.
    NotShared,
    /// The user shared another display than the primary one, or a restore
    /// token restored a display that is no longer primary.
    OtherDisplayShared,
    /// Anything else, with a message for the developer.
    Failed(String),
}

impl From<String> for ScreenCastFailure {
    fn from(message: String) -> Self {
        ScreenCastFailure::Failed(message)
    }
}

impl From<&str> for ScreenCastFailure {
    fn from(message: &str) -> Self {
        ScreenCastFailure::Failed(message.to_string())
    }
}

impl fmt::Display for ScreenCastFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScreenCastFailure::NotShared => {
                formatter.write_str("the user did not share the screen in the screen cast portal's dialog")
            }
            ScreenCastFailure::OtherDisplayShared => {
                formatter.write_str("the screen cast portal shared another display than the primary one")
            }
            ScreenCastFailure::Failed(message) => formatter.write_str(message),
        }
    }
}
