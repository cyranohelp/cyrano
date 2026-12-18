use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A client secret of OpenAI's Realtime API, for one transcription session
/// that the server has configured: its model, its audio format and the
/// desktop app's languages. The desktop app opens the WebSocket at `url` at once, with
/// the secret as its bearer token: the secret expires
/// [`TranscriptionStream::SECRET_LIFETIME_SECONDS`] after it is issued, and a
/// session opened in time outlives it.
///
/// Once the stream has ended, however it did, the desktop app reports its usage
/// with a [`TranscriptionStreamUsage`](crate::TranscriptionStreamUsage) that
/// names `id`.
///
/// The desktop app appends audio of mono signed 16-bit little-endian samples at
/// [`TranscriptionStream::SAMPLE_RATE`], for at most
/// [`TranscriptionStream::MAXIMUM_SECONDS`], then commits it. The session
/// sends the transcript's deltas as the user speaks, and the whole
/// transcript once the audio is committed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TranscriptionStream {
    /// The Realtime API's WebSocket for transcription sessions.
    pub url: String,
    pub client_secret: String,
    /// Names the stream in its usage report.
    pub id: Uuid,
}

impl TranscriptionStream {
    /// Samples per second of the audio, the only rate that the Realtime API
    /// transcribes.
    pub const SAMPLE_RATE: u32 = 24_000;
    /// The most audio that the desktop app streams in one session.
    pub const MAXIMUM_SECONDS: u32 = 30;
    /// Only long enough to connect: the desktop app opens the session at once.
    pub const SECRET_LIFETIME_SECONDS: u32 = 10;
}
