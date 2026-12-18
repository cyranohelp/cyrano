/// The tokens that one answer of the Realtime API used, as its
/// `response.done` reports them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ResponseUsage {
    /// The instructions and the text, all of them text.
    pub(crate) input_tokens: u32,
    /// The answer's text, its reasoning included.
    pub(crate) output_text_tokens: u32,
    pub(crate) output_audio_tokens: u32,
}
