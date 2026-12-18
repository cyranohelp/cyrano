/// What became of a payload that the opener of a nameplate sent before anyone
/// joined it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitingPayloadAddition {
    /// Kept for the joiner.
    Kept,
    /// Refused: the nameplate already keeps as many as it may.
    TooMany,
    /// Not kept: the opener no longer holds the nameplate, or someone joined
    /// it.
    NotWaiting,
}
