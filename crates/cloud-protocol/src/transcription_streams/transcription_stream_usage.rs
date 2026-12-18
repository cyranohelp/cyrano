use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// How much audio the desktop app streamed on one transcription stream, reported
/// once the stream has ended, even when it carried no audio.
///
/// `seconds` is rounded up, and at most
/// [`TranscriptionStream::MAXIMUM_SECONDS`](crate::TranscriptionStream::MAXIMUM_SECONDS).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TranscriptionStreamUsage {
    /// The [`TranscriptionStream`](crate::TranscriptionStream)'s `id`.
    pub stream_id: Uuid,
    pub seconds: u32,
}
