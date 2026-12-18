use crate::{Indication, Step};

/// The guidance model's answer for one screenshot.
#[derive(Clone, Debug, PartialEq)]
pub enum Guidance {
    Step(Step),
    /// Where something is, with nothing to do: the reply to a question.
    Indication(Indication),
    /// The screen is still busy: look again shortly.
    Wait,
    /// The request is done. The message says what was achieved.
    Done {
        message: Option<String>,
        /// Whether the desktop app says so: after several steps, or when the
        /// result does not show on the screen. Otherwise the AI support session ends
        /// silently.
        announce: bool,
    },
    CannotHelp,
}
