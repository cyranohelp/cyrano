/// What recording, in a connection's record, a nameplate it joined did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinedNameplateRecording {
    /// The record names it now.
    Recorded,
    /// The record already named as many joined nameplates as it may:
    /// nothing changed.
    TooMany,
    /// The connection has ended: nothing changed.
    ConnectionEnded,
}
