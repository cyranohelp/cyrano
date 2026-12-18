use cyrano_relay_server::{
    ConnectionId, JoinedNameplateRecording, OpenedNameplate, OpenedNameplateRecording, RelayStorage, RoomJoin,
    StorageFailure, StoredConnection, WaitingPayloadAddition,
};
use cyrano_support_protocol::{Nameplate, RoomId};

/// The relay server's state in one DynamoDB table, whose items all expire
/// with its time to live. Partitions:
/// - `connection#<connection ID>`: the connection (`connection`), with its
///   room once it joined one and its record of the nameplates it opened
///   (`openedNameplate`) and joined (`joinedNameplates`), and its counts of
///   requests (`requests#<hour>`);
/// - `room#<room ID>`: the room's connections (`connections`), until they
///   all leave or it expires, and its counts of room messages
///   (`messages#<hour>`);
/// - `nameplate#<three digits>`: the nameplate (`nameplate`), with its
///   opener, its joiner and its waiting payloads, until it closes or another
///   connection claims it once expired.
///
/// Every method makes the calls its own doc comment names, on the items of
/// its key alone: none queries or scans.
pub(crate) struct DynamoDbRelayStorage {
    pub(crate) client: aws_sdk_dynamodb::Client,
    pub(crate) table_name: String,
}

impl RelayStorage for DynamoDbRelayStorage {
    async fn put_connection(&self, connection_id: &ConnectionId, now: u64) -> Result<(), StorageFailure> {
        self.put_connection_in_table(connection_id, now).await
    }

    async fn connection(&self, connection_id: &ConnectionId) -> Result<Option<StoredConnection>, StorageFailure> {
        self.connection_in_table(connection_id).await
    }

    async fn join_room(
        &self,
        connection_id: &ConnectionId,
        room_id: RoomId,
        maximum_connections: usize,
        expires_at: u64,
        now: u64,
    ) -> Result<RoomJoin, StorageFailure> {
        self.join_room_in_table(connection_id, room_id, maximum_connections, expires_at, now).await
    }

    async fn room_connections(&self, room_id: &RoomId) -> Result<Vec<ConnectionId>, StorageFailure> {
        self.room_connections_in_table(room_id).await
    }

    async fn leave_room(&self, connection_id: &ConnectionId, room_id: &RoomId) -> Result<(), StorageFailure> {
        self.remove_room_connection(connection_id, room_id).await
    }

    async fn delete_connection(
        &self,
        connection_id: &ConnectionId,
    ) -> Result<Option<StoredConnection>, StorageFailure> {
        self.delete_connection_in_table(connection_id).await
    }

    async fn count_request(&self, connection_id: &ConnectionId, hour: u64) -> Result<u32, StorageFailure> {
        self.count_request_in_table(connection_id, hour).await
    }

    async fn count_room_message(&self, room_id: &RoomId, hour: u64) -> Result<u32, StorageFailure> {
        self.count_room_message_in_table(room_id, hour).await
    }

    async fn nameplate(&self, nameplate: Nameplate, now: u64) -> Result<Option<OpenedNameplate>, StorageFailure> {
        self.nameplate_in_table(nameplate, now).await
    }

    async fn claim_nameplate(
        &self,
        nameplate: Nameplate,
        opener: &ConnectionId,
        expires_at: u64,
        now: u64,
    ) -> Result<bool, StorageFailure> {
        self.claim_nameplate_in_table(nameplate, opener, expires_at, now).await
    }

    async fn record_opened_nameplate(
        &self,
        connection_id: &ConnectionId,
        nameplate: Nameplate,
    ) -> Result<OpenedNameplateRecording, StorageFailure> {
        self.record_opened_nameplate_in_table(connection_id, nameplate).await
    }

    async fn join_nameplate(
        &self,
        nameplate: Nameplate,
        joiner: &ConnectionId,
        now: u64,
    ) -> Result<Option<Vec<String>>, StorageFailure> {
        self.join_nameplate_in_table(nameplate, joiner, now).await
    }

    async fn record_joined_nameplate(
        &self,
        connection_id: &ConnectionId,
        nameplate: Nameplate,
        maximum_joined_nameplates: usize,
    ) -> Result<JoinedNameplateRecording, StorageFailure> {
        self.record_joined_nameplate_in_table(connection_id, nameplate, maximum_joined_nameplates).await
    }

    async fn add_waiting_payload(
        &self,
        nameplate: Nameplate,
        opener: &ConnectionId,
        payload: String,
        maximum_waiting_payloads: usize,
    ) -> Result<WaitingPayloadAddition, StorageFailure> {
        self.add_waiting_payload_in_table(nameplate, opener, payload, maximum_waiting_payloads).await
    }

    async fn delete_nameplate(
        &self,
        nameplate: Nameplate,
        member: &ConnectionId,
        now: u64,
    ) -> Result<Option<OpenedNameplate>, StorageFailure> {
        self.delete_nameplate_in_table(nameplate, member, now).await
    }
}
