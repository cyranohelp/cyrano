use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A client secret of OpenAI's Realtime API, for one session that reads a
/// text aloud, whose model and longest answer the server has configured. The
/// desktop app opens the WebSocket at `url` at once, with the secret as its bearer
/// token: the secret expires
/// [`SpeechStream::SECRET_LIFETIME_SECONDS`] after it is issued, and a session
/// opened in time outlives it.
///
/// The desktop app configures the rest of the session itself, as it does with a
/// provider key: its instructions and its voice. It sends the text, and the
/// session answers with audio of mono signed 16-bit little-endian samples at
/// [`SpeechStream::SAMPLE_RATE`]. Once the answer is done, or has failed, the
/// desktop app reports the tokens it used with a
/// [`SpeechStreamUsage`](crate::SpeechStreamUsage) that names `id`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct SpeechStream {
    /// The Realtime API's WebSocket.
    pub url: String,
    pub client_secret: String,
    /// Names the stream in its usage report.
    pub id: Uuid,
}

impl SpeechStream {
    /// Samples per second of the audio, the only rate of PCM that the
    /// Realtime API speaks.
    pub const SAMPLE_RATE: u32 = 24_000;
    /// The most tokens that the session's answer may have, its audio and its
    /// text together.
    pub const MAXIMUM_OUTPUT_TOKENS: u32 = 4096;
    /// Only long enough to connect: the desktop app opens the session at once.
    pub const SECRET_LIFETIME_SECONDS: u32 = 10;
}
