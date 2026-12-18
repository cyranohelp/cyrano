use cyrano_ai_support_session::Language;

/// A made-up spoken request, as `clips/make-clips.sh` reads it aloud, and
/// the text that it reads.
pub(crate) struct Clip {
    pub(crate) name: String,
    pub(crate) language: Language,
    pub(crate) expected_text: String,
    /// The audio, mono, at `sample_rate`, in [-1, 1].
    pub(crate) samples: Vec<f32>,
    pub(crate) sample_rate: u32,
}
