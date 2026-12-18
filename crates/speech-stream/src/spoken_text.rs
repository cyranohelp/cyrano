use std::sync::Arc;

use cyrano_ai_support_session::Language;

/// A text that was read aloud whole, with its audio.
pub(crate) struct SpokenText {
    pub(crate) text: String,
    pub(crate) language: Language,
    /// The answer's samples, at the speech stream's rate.
    pub(crate) samples: Arc<Vec<f32>>,
}
