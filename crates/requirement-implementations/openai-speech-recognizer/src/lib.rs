//! Recognizes speech while the user speaks: the microphone's audio goes
//! straight to OpenAI's Realtime API, with the user's provider key or a
//! secret that Cyrano's server issues, and the transcript comes back as the
//! user speaks.

mod cloud_requirement_error;
mod heard_speech;
mod openai_speech_recognizer;
mod opened_stream;
mod realtime_event;
mod run_transcription_stream;
mod stream_failure;
mod transcription_endpoint;

pub use openai_speech_recognizer::OpenAiSpeechRecognizer;
pub use transcription_endpoint::TranscriptionEndpoint;
