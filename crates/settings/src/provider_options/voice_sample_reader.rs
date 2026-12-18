use crate::VoiceSample;

/// Reads a voice sample aloud with its AI provider's speech synthesizer. The
/// entrypoint implements it; the call returns once the sentence has been
/// read, or has failed, which only the standard error says, so the window
/// makes it off its thread.
pub trait VoiceSampleReader: Send + Sync {
    fn read_aloud(&self, voice_sample: VoiceSample);
}
