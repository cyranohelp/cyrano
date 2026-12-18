/// What joining a room did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomJoin {
    /// The connection is now in the room.
    Joined,
    /// The connection was already in a room: nothing changed.
    AlreadyInRoom,
    /// The room had no space left for the connection: nothing changed.
    Full,
}
