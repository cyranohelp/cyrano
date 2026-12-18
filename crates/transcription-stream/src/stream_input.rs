use cyrano_ai_support_session::RecordedAudio;

/// What the AI support session's thread sends a transcription stream's thread.
pub(crate) enum StreamInput {
    Audio(RecordedAudio),
    /// The user has finished speaking.
    End,
}
