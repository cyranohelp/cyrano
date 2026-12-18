/// One query of a memory record's conversation and the answer to it, as
/// the memory keeps them, without the instructions and the screenshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RememberedExchange {
    pub query_text: String,
    /// The answer's JSON text, not parsed; none when the model refused.
    pub answer_text: Option<String>,
}
