use cyrano_support_protocol::Nameplate;

/// What recording, in a connection's record, the nameplate it opened did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenedNameplateRecording {
    /// The record names the nameplate now, in place of `replaced_nameplate`,
    /// the one it named before, if any.
    Recorded { replaced_nameplate: Option<Nameplate> },
    /// The connection has ended: nothing changed.
    ConnectionEnded,
}
