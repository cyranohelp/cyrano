/// How the shortcut starts an AI support session and ends the speech.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutMode {
    /// Held while the user speaks: pressing it starts listening, releasing it
    /// ends the speech.
    PushToTalk,
    /// Pressed once to start listening, and again to end the speech.
    PressTwice,
}
