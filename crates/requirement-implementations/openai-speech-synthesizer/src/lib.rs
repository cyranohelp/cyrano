//! Reads texts aloud: each text goes straight to OpenAI's Realtime API, with
//! the user's provider key or a secret that Cyrano's server issues, and its
//! audio plays as it comes back.

mod openai_speech_synthesizer;
mod opened_speech_stream;
mod response_usage;
mod run_speech_stream;
mod speech_endpoint;
mod speech_event;
mod stream_failure;

pub use openai_speech_synthesizer::OpenAiSpeechSynthesizer;
pub use speech_endpoint::SpeechEndpoint;
