//! What the speech streams of every AI provider do alike. Each speech
//! synthesizer reads aloud through a [`SpeechStreamReader`], and only speaks
//! its provider's protocol: it plays the audio as it arrives, decoded with
//! [`pcm16_samples`], with a [`PcmPlayer`].

mod pcm16_samples;
mod pcm_player;
mod speech_stream_reader;
mod spoken_text;

pub use pcm_player::PcmPlayer;
pub use pcm16_samples::pcm16_samples;
pub use speech_stream_reader::SpeechStreamReader;
