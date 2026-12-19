//! The desktop app's logic, `AiSupportSession`, which runs one AI support session after another: the
//! states it publishes, the commands it receives, and the requirement traits
//! it owns.

mod ai_support_session;
mod command;
mod geometry;
mod guidance_types;
mod helper_voice;
mod language;
mod logic;
mod next_button_label;
mod phase;
mod problem;
mod published_state;
mod remote_support_session_phase;
mod request;
mod requirement_traits;
mod requirements;
mod run_ai_support_session;
mod state;
mod voice;

pub use ai_support_session::AiSupportSession;
pub use command::Command;
pub use geometry::{PixelPoint, PixelRect};
pub use guidance_types::{
    CautionLevel, ClickStep, Guidance, GuidanceInLanguage, GuidanceQuery, Indication, ManualStep, QueryReason,
    QueryTokens, Step, StepOutcome, SuggestedAction,
};
pub use helper_voice::HelperVoice;
pub use language::Language;
pub use next_button_label::next_button_label;
pub use phase::Phase;
pub use problem::Problem;
pub use published_state::PublishedState;
pub use remote_support_session_phase::RemoteSupportSessionPhase;
pub use request::Request;
pub use requirement_traits::{
    Clock, GuidanceConversation, GuidanceModel, Helper, HelperCall, HelperCallReceiver, KeyObserver, Microphone,
    Pending, PointerObserver, PointerSnapshot, PressCounts, RecordedAudio, Recording, RemoteSupportSession,
    RemoteSupportSessionState, RequirementError, ScreenCapturer, Screenshot, SoundEffect, SoundEffectPlayer,
    SpeechRecognizer, SpeechSynthesizer, Transcription, UpdateInstaller,
};
pub use requirements::Requirements;
pub use run_ai_support_session::run_ai_support_session;
pub use state::State;
pub use voice::Voice;
