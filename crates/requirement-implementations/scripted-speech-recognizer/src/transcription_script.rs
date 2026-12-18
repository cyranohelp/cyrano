use std::collections::VecDeque;

use cyrano_ai_support_session::RequirementError;

/// What one scripted transcription hears and how it ends.
pub(crate) struct TranscriptionScript {
    pub(crate) transcripts: VecDeque<String>,
    /// Given once the transcripts have all been given.
    pub(crate) failure_while_listening: Option<RequirementError>,
    pub(crate) final_transcript: Result<String, RequirementError>,
}

impl TranscriptionScript {
    pub(crate) fn new(
        transcripts: &[&str],
        failure_while_listening: Option<RequirementError>,
        final_transcript: Result<String, RequirementError>,
    ) -> TranscriptionScript {
        TranscriptionScript {
            transcripts: transcripts.iter().map(|transcript| transcript.to_string()).collect(),
            failure_while_listening,
            final_transcript,
        }
    }
}
