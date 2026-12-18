//! Reads texts aloud: each text goes straight to Gemini's Live API, with the
//! user's provider key, and its audio plays as it comes back.

mod gemini_speech_synthesizer;
mod live_message;
mod run_speech_stream;
mod stream_failure;

pub use gemini_speech_synthesizer::GeminiSpeechSynthesizer;
