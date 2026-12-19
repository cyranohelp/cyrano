/// The tokens that one query to the guidance model cost, as its AI
/// provider counts them: what it read, of which the part it had cached, and
/// what it wrote, reasoning included.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QueryTokens {
    pub input_tokens: u64,
    /// The part of the input tokens that the AI provider read from its cache,
    /// which it charges less for.
    pub cached_input_tokens: u64,
    pub output_tokens: u64,
}
