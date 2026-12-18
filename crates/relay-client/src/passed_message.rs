use cyrano_support_protocol::{Nameplate, RoomMessage};

/// A message that the relay server passes on its own, apart from the answers
/// to requests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PassedMessage {
    /// A room message from another connection of this connection's room.
    RoomMessage(RoomMessage),
    /// A pairing payload from the nameplate's other connection.
    NameplatePayload { nameplate: Nameplate, payload: String },
    /// The nameplate's other connection closed it, or left.
    NameplateClosed { nameplate: Nameplate },
}
