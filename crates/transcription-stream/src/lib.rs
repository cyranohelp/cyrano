//! What the transcription streams of every AI provider do alike. Each speech
//! recognizer starts its stream with [`start_transcription_stream`], and only
//! speaks its provider's protocol: it takes the audio in chunks from the
//! [`TranscriptionChannel`], publishes the transcript as it comes, and
//! returns the final transcript, which becomes the request.

mod audio_input;
mod pcm16_resampler;
mod start_transcription_stream;
mod stream_input;
mod stream_transcription;
mod transcription_channel;

pub use audio_input::AudioInput;
pub use start_transcription_stream::start_transcription_stream;
pub use transcription_channel::TranscriptionChannel;
