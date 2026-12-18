//! Recognizes speech while the user speaks: the microphone's audio goes
//! straight to Gemini's Live API, with the user's provider key, and the
//! transcript comes back as the user speaks.

mod gemini_speech_recognizer;
mod heard_speech;
mod live_message;
mod run_transcription_stream;
mod stream_failure;

pub use gemini_speech_recognizer::GeminiSpeechRecognizer;
