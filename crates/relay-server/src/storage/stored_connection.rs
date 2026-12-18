use cyrano_support_protocol::{Nameplate, RoomId};

/// A connection as the storage keeps it, from its start to its end: its room
/// and its record of the nameplates it opened and joined, through which the
/// server finds them without reading any other connection's. The record may
/// name a nameplate that has closed or expired since, and that another
/// connection may have opened again: every use reads the nameplate again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredConnection {
    /// The room it joined, if it has.
    pub room_id: Option<RoomId>,
    /// The nameplate it opened last, if it has opened one.
    pub opened_nameplate: Option<Nameplate>,
    /// The nameplates it joined, each once, in no particular order: at most
    /// as many as a connection may join over its life.
    pub joined_nameplates: Vec<Nameplate>,
}
