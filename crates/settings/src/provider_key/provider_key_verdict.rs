/// What an AI provider answered about a provider key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderKeyVerdict {
    Accepted,
    Refused,
    /// The provider could not be asked, as without a network, or answered
    /// something else.
    Unknown,
}
