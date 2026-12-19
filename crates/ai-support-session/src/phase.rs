use crate::{ClickStep, Helper, Indication, ManualStep, Problem, RemoteSupportSessionPhase, Request};

/// Where `AiSupportSession` is: idle, at a point of an AI support session,
/// at a helper call, or in the remote support session that answers it.
#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    /// No AI support session or remote support session: only the tray icon
    /// and the shortcut are there.
    Idle,
    Listening {
        /// The most recent microphone levels, oldest first, from 0 to 1.
        levels: Vec<f32>,
        /// What the speech recognizer has heard so far, which more speech
        /// may still revise. Empty until it hears something.
        transcript: String,
    },
    /// The speech recognizer is finishing the transcript.
    Transcribing,
    NotHeard,
    /// The desktop app is looking at the screen for the first time in the AI
    /// support session, or for a request made within it: a follow-up question
    /// or an accepted suggested action, which is then `request`.
    Looking {
        request: Request,
        /// Whether the user clicked during the look, which the click did not
        /// reach, and was told to wait.
        told_to_wait: bool,
    },
    /// The desktop app is hidden, so that the screenshot does not show it.
    Hidden,
    /// The desktop app is looking at the screen after a step, or waits to look
    /// again.
    Checking {
        /// As while looking.
        told_to_wait: bool,
        /// Whether the look has taken its screenshot and asked the guidance
        /// model, from when the user's click could make its answer out of
        /// date: not while the screen settles, nor while the model's wait
        /// lasts.
        screenshot_taken: bool,
    },
    ClickStep {
        number: u32,
        step: ClickStep,
        /// Whether the panel shows the next button, which ends the step as
        /// it ends a manual step: where the AI support session cannot see
        /// the user's click, which otherwise ends it.
        ends_with_next_button: bool,
    },
    ManualStep {
        number: u32,
        step: ManualStep,
    },
    /// The answer to a question about the screen, until the user closes it,
    /// clicks anywhere but on the panel, accepts one of its suggested
    /// actions or asks a follow-up.
    Indication {
        indication: Indication,
    },
    /// Shown briefly, then the AI support session ends by itself.
    Done {
        message: Option<String>,
    },
    CannotHelp,
    /// The remote support session with `helper` that answers their helper
    /// call, and its end.
    RemoteSupportSession {
        helper: Helper,
        remote_support_session_phase: RemoteSupportSessionPhase,
    },
    /// The helper call of `helper` rings, until the user answers or
    /// declines it, for a minute at most.
    HelperCall {
        helper: Helper,
    },
    /// The missed call of `helper`: their helper call that rang without an
    /// answer, that they hung up, or that came while the user was busy,
    /// until the user closes it.
    MissedCall {
        helper: Helper,
    },
    /// A newer release waits for the user's yes, while the desktop app is
    /// idle, until the user installs it or leaves it for later.
    UpdateOffer,
    /// A requirement failed: the guidance model, the speech recognizer, the
    /// microphone or the screen.
    Problem {
        problem: Problem,
    },
}
