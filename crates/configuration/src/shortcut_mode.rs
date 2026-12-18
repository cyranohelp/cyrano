use serde::{Deserialize, Serialize};

/// How the shortcut starts an AI support session and ends the speech.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum ShortcutMode {
    /// Held while the user speaks: pressing it starts listening, releasing it
    /// ends the speech.
    #[default]
    #[serde(rename = "push_to_talk")]
    PushToTalk,
    /// Pressed once to start listening, and again to end the speech.
    #[serde(rename = "press_twice")]
    PressTwice,
}

impl ShortcutMode {
    pub const ALL: [ShortcutMode; 2] = [ShortcutMode::PushToTalk, ShortcutMode::PressTwice];
}
