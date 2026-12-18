use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use cyrano_support_protocol::RoomContent;

use crate::room::helper_room::{HelperRoom, HelperRoomCommand};

/// The longest wait for the room's thread to send a message: the relay
/// client waits 15 seconds at most for each answer.
const SEND_TIMEOUT: Duration = Duration::from_secs(20);

/// A remote support session's link to the room of its helper, whose
/// connection the room keeps: it sends through it, and receives the
/// signaling that support apps send, until the connection has been lost too
/// long, or another link takes its place.
pub(crate) struct RoomLink {
    helper_room: HelperRoom,
    room_contents: Receiver<RoomContent>,
}

impl RoomLink {
    pub(crate) fn new(helper_room: HelperRoom, room_contents: Receiver<RoomContent>) -> RoomLink {
        RoomLink { helper_room, room_contents }
    }

    /// Sends `room_content` to the support apps in the room. An error means
    /// that it did not leave, but the connection may come back.
    pub(crate) fn send(&mut self, room_content: &RoomContent) -> Result<(), String> {
        let (sent, sent_receiver) = channel();
        self.helper_room.command(HelperRoomCommand::Send { room_content: room_content.clone(), sent: Some(sent) });
        sent_receiver.recv_timeout(SEND_TIMEOUT).map_err(|error| format!("the room did not send: {error}"))?
    }

    /// The next signaling that a support app sent, waiting for it at most
    /// `timeout`: None when none came. An error means that the link has
    /// ended for good.
    pub(crate) fn receive(&mut self, timeout: Duration) -> Result<Option<RoomContent>, String> {
        match self.room_contents.recv_timeout(timeout) {
            Ok(room_content) => Ok(Some(room_content)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err("the relay server cannot be reached again".to_string()),
        }
    }
}
