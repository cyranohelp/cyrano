//! The wire protocol between the desktop app and Cyrano's server, at
//! `https://api.cyrano.help`: JSON over HTTPS, one request and one answer per
//! route. Transcription streams and speech streams alone go elsewhere: the
//! server issues a client secret of OpenAI's Realtime API, with which the
//! desktop app streams the recording to OpenAI, or the text to read aloud and its
//! audio back. Every route except [`Route::Info`] wants the header
//! `Authorization: Bearer <OAuth access token>`.
//!
//! A failed request answers with an [`ErrorAnswer`] and the HTTP status of
//! its [`ErrorCode`]. Amounts of money are integers in micro-USD (one
//! millionth of a US dollar).

mod account;
mod desktop_app_user_agent;
mod error_answer;
mod error_code;
mod guidance_types;
mod language;
mod plan;
mod platform;
mod redeem_invitation_request;
#[cfg(test)]
mod released_desktop_app_compatibility;
mod route;
mod speech_streams;
mod transcription_streams;

pub use account::Account;
pub use desktop_app_user_agent::DesktopAppUserAgent;
pub use error_answer::ErrorAnswer;
pub use error_code::ErrorCode;
pub use guidance_types::{EndConversationRequest, GuidanceAnswer, GuidanceRequest, QueryReason, StepOutcome};
pub use language::Language;
pub use plan::Plan;
pub use platform::Platform;
pub use redeem_invitation_request::RedeemInvitationRequest;
pub use route::Route;
pub use speech_streams::{SpeechStream, SpeechStreamRequest, SpeechStreamUsage};
pub use transcription_streams::{TranscriptionStream, TranscriptionStreamRequest, TranscriptionStreamUsage};
