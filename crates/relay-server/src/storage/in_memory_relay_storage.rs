use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use cyrano_support_protocol::{Nameplate, RoomId};

use crate::storage::kept_nameplate::KeptNameplate;
use crate::storage::kept_room::KeptRoom;
use crate::{
    ConnectionId, JoinedNameplateRecording, OpenedNameplate, OpenedNameplateRecording, RelayStorage, RoomJoin,
    StorageFailure, StoredConnection, WaitingPayloadAddition,
};

/// The relay server's state in memory, lost when the process ends: for the
/// local server and the tests. It never fails, and its futures are ready at
/// once.
#[derive(Default)]
pub(crate) struct InMemoryRelayStorage {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    connections: HashMap<ConnectionId, StoredConnection>,
    rooms: HashMap<RoomId, KeptRoom>,
    request_counts: HashMap<(ConnectionId, u64), u32>,
    room_message_counts: HashMap<(RoomId, u64), u32>,
    nameplates: HashMap<Nameplate, KeptNameplate>,
    /// The connections that end, in the tests, right before the server
    /// next records a nameplate for them.
    #[cfg(test)]
    connections_ending_before_their_next_record: std::collections::HashSet<ConnectionId>,
}

impl InMemoryRelayStorage {
    fn state(&self) -> MutexGuard<'_, State> {
        // Every change to the state completes under the lock, so a thread
        // that panicked holding it left it whole.
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl State {
    /// Takes the connection out of the room's connections, and forgets the
    /// room with its last one.
    fn remove_from_room(&mut self, connection_id: &ConnectionId, room_id: &RoomId) {
        if let Some(kept_room) = self.rooms.get_mut(room_id) {
            kept_room.connections.remove(connection_id);
            if kept_room.connections.is_empty() {
                self.rooms.remove(room_id);
            }
        }
    }

    /// The connection's record, to change it: `None` once it has ended.
    fn connection_to_record(&mut self, connection_id: &ConnectionId) -> Option<&mut StoredConnection> {
        #[cfg(test)]
        if self.connections_ending_before_their_next_record.remove(connection_id) {
            self.connections.remove(connection_id);
        }
        self.connections.get_mut(connection_id)
    }
}

impl RelayStorage for InMemoryRelayStorage {
    async fn put_connection(&self, connection_id: &ConnectionId, _now: u64) -> Result<(), StorageFailure> {
        let connection = StoredConnection { room_id: None, opened_nameplate: None, joined_nameplates: Vec::new() };
        self.state().connections.insert(connection_id.clone(), connection);
        Ok(())
    }

    async fn connection(&self, connection_id: &ConnectionId) -> Result<Option<StoredConnection>, StorageFailure> {
        Ok(self.state().connections.get(connection_id).cloned())
    }

    async fn join_room(
        &self,
        connection_id: &ConnectionId,
        room_id: RoomId,
        maximum_connections: usize,
        expires_at: u64,
        now: u64,
    ) -> Result<RoomJoin, StorageFailure> {
        let mut state = self.state();
        let State { connections, rooms, .. } = &mut *state;
        let Some(connection) = connections.get_mut(connection_id).filter(|connection| connection.room_id.is_none())
        else {
            return Ok(RoomJoin::AlreadyInRoom);
        };
        if !rooms.entry(room_id).or_default().take(connection_id, maximum_connections, expires_at, now) {
            return Ok(RoomJoin::Full);
        }
        connection.room_id = Some(room_id);
        Ok(RoomJoin::Joined)
    }

    async fn room_connections(&self, room_id: &RoomId) -> Result<Vec<ConnectionId>, StorageFailure> {
        Ok(self
            .state()
            .rooms
            .get(room_id)
            .map(|kept_room| kept_room.connections.iter().cloned().collect())
            .unwrap_or_default())
    }

    async fn leave_room(&self, connection_id: &ConnectionId, room_id: &RoomId) -> Result<(), StorageFailure> {
        self.state().remove_from_room(connection_id, room_id);
        Ok(())
    }

    async fn delete_connection(
        &self,
        connection_id: &ConnectionId,
    ) -> Result<Option<StoredConnection>, StorageFailure> {
        Ok(self.state().connections.remove(connection_id))
    }

    async fn count_request(&self, connection_id: &ConnectionId, hour: u64) -> Result<u32, StorageFailure> {
        let mut state = self.state();
        state.request_counts.retain(|(_, counted_hour), _| *counted_hour >= hour);
        let count = state.request_counts.entry((connection_id.clone(), hour)).or_insert(0);
        *count += 1;
        Ok(*count)
    }

    async fn count_room_message(&self, room_id: &RoomId, hour: u64) -> Result<u32, StorageFailure> {
        let mut state = self.state();
        state.room_message_counts.retain(|(_, counted_hour), _| *counted_hour >= hour);
        let count = state.room_message_counts.entry((*room_id, hour)).or_insert(0);
        *count += 1;
        Ok(*count)
    }

    async fn nameplate(&self, nameplate: Nameplate, now: u64) -> Result<Option<OpenedNameplate>, StorageFailure> {
        let state = self.state();
        let kept_nameplate = state.nameplates.get(&nameplate).filter(|kept_nameplate| kept_nameplate.is_open(now));
        Ok(kept_nameplate.map(|kept_nameplate| kept_nameplate.opened(nameplate)))
    }

    async fn claim_nameplate(
        &self,
        nameplate: Nameplate,
        opener: &ConnectionId,
        expires_at: u64,
        now: u64,
    ) -> Result<bool, StorageFailure> {
        let mut state = self.state();
        if state.nameplates.get(&nameplate).is_some_and(|kept_nameplate| kept_nameplate.is_open(now)) {
            return Ok(false);
        }
        let kept_nameplate =
            KeptNameplate { opener: opener.clone(), joiner: None, waiting_payloads: Vec::new(), expires_at };
        state.nameplates.insert(nameplate, kept_nameplate);
        Ok(true)
    }

    async fn record_opened_nameplate(
        &self,
        connection_id: &ConnectionId,
        nameplate: Nameplate,
    ) -> Result<OpenedNameplateRecording, StorageFailure> {
        let mut state = self.state();
        let Some(connection) = state.connection_to_record(connection_id) else {
            return Ok(OpenedNameplateRecording::ConnectionEnded);
        };
        let replaced_nameplate = connection.opened_nameplate.replace(nameplate);
        Ok(OpenedNameplateRecording::Recorded { replaced_nameplate })
    }

    async fn join_nameplate(
        &self,
        nameplate: Nameplate,
        joiner: &ConnectionId,
        now: u64,
    ) -> Result<Option<Vec<String>>, StorageFailure> {
        let mut state = self.state();
        let Some(kept_nameplate) = state.nameplates.get_mut(&nameplate).filter(|kept_nameplate| {
            kept_nameplate.is_open(now) && kept_nameplate.joiner.is_none() && kept_nameplate.opener != *joiner
        }) else {
            return Ok(None);
        };
        kept_nameplate.joiner = Some(joiner.clone());
        Ok(Some(std::mem::take(&mut kept_nameplate.waiting_payloads)))
    }

    async fn record_joined_nameplate(
        &self,
        connection_id: &ConnectionId,
        nameplate: Nameplate,
        maximum_joined_nameplates: usize,
    ) -> Result<JoinedNameplateRecording, StorageFailure> {
        let mut state = self.state();
        let Some(connection) = state.connection_to_record(connection_id) else {
            return Ok(JoinedNameplateRecording::ConnectionEnded);
        };
        // Refused at the maximum even for a nameplate that the record names
        // already, as the deployed storage's condition refuses it.
        if connection.joined_nameplates.len() >= maximum_joined_nameplates {
            return Ok(JoinedNameplateRecording::TooMany);
        }
        if !connection.joined_nameplates.contains(&nameplate) {
            connection.joined_nameplates.push(nameplate);
        }
        Ok(JoinedNameplateRecording::Recorded)
    }

    async fn add_waiting_payload(
        &self,
        nameplate: Nameplate,
        opener: &ConnectionId,
        payload: String,
        maximum_waiting_payloads: usize,
    ) -> Result<WaitingPayloadAddition, StorageFailure> {
        let mut state = self.state();
        let Some(kept_nameplate) = state
            .nameplates
            .get_mut(&nameplate)
            .filter(|kept_nameplate| kept_nameplate.opener == *opener && kept_nameplate.joiner.is_none())
        else {
            return Ok(WaitingPayloadAddition::NotWaiting);
        };
        if kept_nameplate.waiting_payloads.len() >= maximum_waiting_payloads {
            return Ok(WaitingPayloadAddition::TooMany);
        }
        kept_nameplate.waiting_payloads.push(payload);
        Ok(WaitingPayloadAddition::Kept)
    }

    async fn delete_nameplate(
        &self,
        nameplate: Nameplate,
        member: &ConnectionId,
        now: u64,
    ) -> Result<Option<OpenedNameplate>, StorageFailure> {
        let mut state = self.state();
        if !state
            .nameplates
            .get(&nameplate)
            .is_some_and(|kept_nameplate| kept_nameplate.is_open(now) && kept_nameplate.has_member(member))
        {
            return Ok(None);
        }
        Ok(state.nameplates.remove(&nameplate).map(|kept_nameplate| kept_nameplate.opened(nameplate)))
    }
}

#[cfg(test)]
impl InMemoryRelayStorage {
    /// Forgets the connection but leaves it in its room's connections, as a
    /// connection ending between the two writes of the deployed `join_room`
    /// does.
    pub(crate) fn forget_connection_left_in_its_room(&self, connection_id: &ConnectionId) {
        self.state().connections.remove(connection_id);
    }

    /// Makes the connection end right before the server next records a
    /// nameplate for it, as a connection whose end the deployed server
    /// handles between a nameplate's write and the record's.
    pub(crate) fn end_connection_before_its_next_record(&self, connection_id: &ConnectionId) {
        self.state().connections_ending_before_their_next_record.insert(connection_id.clone());
    }
}
