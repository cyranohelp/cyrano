use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;
use std::time::{Duration, Instant};

use cyrano_relay_client::{PassedMessage, RelayClient, RelayFailure};
use cyrano_support_protocol::{Role, RoomContent, RoomKeys, RoomMessage};

/// The first wait between two attempts to reconnect to the relay server,
/// which doubles after each failed attempt.
const FIRST_RECONNECTION_INTERVAL: Duration = Duration::from_secs(2);
/// The longest wait between two attempts: a relay server that cannot be
/// reached is tried again at least this often, for as long as the desktop
/// app runs.
const LONGEST_RECONNECTION_INTERVAL: Duration = Duration::from_secs(60);

/// The desktop app's connection to the room of a support key, through the relay
/// server, as `docs/support-protocol.md` specifies: it seals what it sends
/// as the desktop app, and opens only what support apps send. It connects
/// and joins the room on a thread of its own, at first and whenever the
/// connection closes, as API Gateway closes every connection after 10 idle
/// minutes and after 2 hours, for as long as it lasts, waiting longer after
/// each failed attempt: what uses it meanwhile does not wait for it.
pub(crate) struct RoomConnection {
    relay_url: String,
    room_keys: RoomKeys,
    /// None while the connection is lost.
    relay_client: Option<RelayClient>,
    /// When the connection was lost, while it is: when the connection
    /// started, until the room is first joined.
    lost_at: Option<Instant>,
    /// When the desktop app last tried to reconnect, while the connection is lost.
    reconnected_at: Option<Instant>,
    /// How long it waits after that attempt before the next.
    reconnection_interval: Duration,
    /// The attempt to reconnect that runs, if any: it gives the joined
    /// connection.
    reconnection: Option<Receiver<Result<RelayClient, RelayFailure>>>,
}

impl RoomConnection {
    /// Starts connecting to the relay server at `relay_url` and joining the
    /// room of `room_keys`, without waiting for it, as after a lost
    /// connection: a relay server that does not answer then keeps nothing
    /// waiting, not even dropping the connection.
    pub(crate) fn connect(relay_url: &str, room_keys: RoomKeys) -> RoomConnection {
        let mut room_connection = RoomConnection {
            relay_url: relay_url.to_string(),
            room_keys,
            relay_client: None,
            lost_at: Some(Instant::now()),
            reconnected_at: None,
            reconnection_interval: FIRST_RECONNECTION_INTERVAL,
            reconnection: None,
        };
        room_connection.reconnect();
        room_connection
    }

    /// When the connection was lost, while it is.
    pub(crate) fn lost_at(&self) -> Option<Instant> {
        self.lost_at
    }

    /// While the connection is lost, tries to reconnect at once, as the waits
    /// after failed attempts start over, unless an attempt runs already.
    pub(crate) fn reconnect_now(&mut self) {
        // Takes the result of an attempt that has ended.
        self.reconnect();
        if self.lost_at.is_none() || self.reconnection.is_some() {
            return;
        }
        self.reconnected_at = None;
        self.reconnection_interval = FIRST_RECONNECTION_INTERVAL;
        self.reconnect();
    }

    /// Sends `room_content` to the support apps in the room. An error means
    /// that it did not leave, but the connection may come back.
    pub(crate) fn send(&mut self, room_content: &RoomContent) -> Result<(), String> {
        self.reconnect();
        let Some(relay_client) = &self.relay_client else {
            return Err("the connection to the relay server is lost".to_string());
        };
        let room_message = RoomMessage::seal(&self.room_keys, Role::DesktopApp, room_content);
        match relay_client.send(room_message) {
            Ok(()) => Ok(()),
            Err(relay_failure) => {
                self.lost(&relay_failure);
                Err(relay_failure.to_string())
            }
        }
    }

    /// The next content that a support app sent, waiting for it at most
    /// `timeout`: None when none came, when what came does not open, or
    /// while the connection is lost.
    pub(crate) fn receive(&mut self, timeout: Duration) -> Option<RoomContent> {
        self.reconnect();
        let Some(relay_client) = &self.relay_client else {
            thread::sleep(timeout);
            return None;
        };
        match relay_client.receive(timeout) {
            Ok(Some(PassedMessage::RoomMessage(room_message))) => {
                // A room message that does not open is no support app's.
                room_message.open(&self.room_keys, Role::DesktopApp).ok()
            }
            // Nameplates are the pairing's, on another connection.
            Ok(Some(PassedMessage::NameplatePayload { .. } | PassedMessage::NameplateClosed { .. }) | None) => None,
            Err(relay_failure) => {
                self.lost(&relay_failure);
                None
            }
        }
    }

    fn lost(&mut self, relay_failure: &RelayFailure) {
        match relay_failure {
            RelayFailure::Connection(_) => {
                eprintln!("cyrano: the connection to the relay server is lost: {relay_failure}");
                self.relay_client = None;
                self.lost_at.get_or_insert_with(Instant::now);
            }
            // The connection is still in the room.
            RelayFailure::Refused { .. }
            | RelayFailure::RateLimited
            | RelayFailure::TooLarge
            | RelayFailure::RoomFull
            | RelayFailure::UnexpectedAnswer(_) => {}
        }
    }

    /// While the connection is lost, takes the connection that an attempt
    /// to reconnect joined, or starts an attempt once the wait after the
    /// last one has passed, without waiting for it.
    fn reconnect(&mut self) {
        if self.lost_at.is_none() {
            return;
        }
        if let Some(reconnection) = &self.reconnection {
            match reconnection.try_recv() {
                Ok(Ok(relay_client)) => {
                    self.relay_client = Some(relay_client);
                    self.lost_at = None;
                    self.reconnected_at = None;
                    self.reconnection_interval = FIRST_RECONNECTION_INTERVAL;
                    self.reconnection = None;
                    return;
                }
                Ok(Err(relay_failure)) => {
                    eprintln!("cyrano: the room cannot be joined: {relay_failure}");
                    self.reconnection = None;
                    self.reconnection_interval = (self.reconnection_interval * 2).min(LONGEST_RECONNECTION_INTERVAL);
                }
                Err(TryRecvError::Empty) => {}
                // Its thread is gone without a result.
                Err(TryRecvError::Disconnected) => self.reconnection = None,
            }
        }
        if self.reconnection.is_some()
            || self.reconnected_at.is_some_and(|reconnected_at| reconnected_at.elapsed() < self.reconnection_interval)
        {
            return;
        }
        self.reconnected_at = Some(Instant::now());
        let (joined_relay_client, reconnection) = channel();
        let relay_url = self.relay_url.clone();
        let room_keys = self.room_keys.clone();
        // Nothing waits for the thread: a connection that it joins after the
        // room was left closes as its receiver drops it.
        thread::spawn(move || {
            let _ = joined_relay_client.send(join_room(&relay_url, &room_keys));
        });
        self.reconnection = Some(reconnection);
    }
}

fn join_room(relay_url: &str, room_keys: &RoomKeys) -> Result<RelayClient, RelayFailure> {
    let relay_client = RelayClient::connect(relay_url)?;
    relay_client.join_room(room_keys.join_token())?;
    Ok(relay_client)
}

/// Against a local relay server in the test's process, on a free port, with
/// a relay client in the support app's place.
#[cfg(test)]
mod tests {
    use cyrano_relay_server::LocalRelayServer;
    use cyrano_support_protocol::{RemoteSupportSessionId, SupportKey};

    use super::*;

    #[test]
    fn a_dropped_connection_joins_the_room_again_and_receives_its_messages() {
        // Setup SUT
        let local_relay_server = LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap();
        let support_key = SupportKey::generate();
        let mut room_connection = RoomConnection::connect(local_relay_server.url(), RoomKeys::derive(&support_key));
        // It joins the room on a thread of its own, which receiving takes.
        let deadline = Instant::now() + Duration::from_secs(10);
        while room_connection.lost_at().is_some() && Instant::now() < deadline {
            room_connection.receive(Duration::from_millis(10));
        }
        local_relay_server.drop_connections();
        let support_app = RelayClient::connect(local_relay_server.url()).unwrap();
        support_app.join_room(RoomKeys::derive(&support_key).join_token()).unwrap();

        // Exercise
        // A room message reaches only the connections in the room when it is
        // sent: the support app sends until the desktop app has joined again.
        let ready = RoomContent::Ready { remote_support_session_id: RemoteSupportSessionId::generate() };
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut received_room_content = None;
        while received_room_content.is_none() && Instant::now() < deadline {
            support_app.send(RoomMessage::seal(&RoomKeys::derive(&support_key), Role::SupportApp, &ready)).unwrap();
            received_room_content = room_connection.receive(Duration::from_millis(200));
        }

        // Verify
        assert_eq!(received_room_content, Some(ready));
    }
}
