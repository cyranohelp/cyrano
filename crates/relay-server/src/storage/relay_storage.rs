use std::future::Future;

use cyrano_support_protocol::{Nameplate, RoomId};

use crate::{
    ConnectionId, JoinedNameplateRecording, OpenedNameplate, OpenedNameplateRecording, RoomJoin, StorageFailure,
    StoredConnection, WaitingPayloadAddition,
};

/// Where the relay server keeps its state: the connections, each with the
/// room it joined and its record of the nameplates it opened and joined,
/// each room's connections, the counts of requests and room messages, and
/// the open nameplates. Times are milliseconds since the Unix epoch. The
/// server decides everything; the storage only keeps, and makes each write
/// that a concurrent one could spoil conditional, as each method says.
/// Nothing in it outlives a connection by long.
///
/// Every method reads and writes a bounded number of items, whatever other
/// connections do: nothing lists every nameplate, or every connection. A
/// method that names a nameplate or a connection touches only its item.
pub trait RelayStorage: Send + Sync {
    /// Keeps a new connection, in no room and with no nameplate.
    fn put_connection(
        &self,
        connection_id: &ConnectionId,
        now: u64,
    ) -> impl Future<Output = Result<(), StorageFailure>> + Send;

    /// Reads the connection: `None` once it has ended.
    fn connection(
        &self,
        connection_id: &ConnectionId,
    ) -> impl Future<Output = Result<Option<StoredConnection>, StorageFailure>> + Send;

    /// Puts the connection in the room `room_id`, only if it is in no room
    /// yet and the room has fewer than `maximum_connections`, or has expired
    /// by `now`: a room that has expired takes the connection alone in place
    /// of all its connections. A room that the connection joins expires at
    /// `expires_at`.
    fn join_room(
        &self,
        connection_id: &ConnectionId,
        room_id: RoomId,
        maximum_connections: usize,
        expires_at: u64,
        now: u64,
    ) -> impl Future<Output = Result<RoomJoin, StorageFailure>> + Send;

    /// The connections in the room `room_id`.
    fn room_connections(
        &self,
        room_id: &RoomId,
    ) -> impl Future<Output = Result<Vec<ConnectionId>, StorageFailure>> + Send;

    /// Takes the connection out of the room `room_id`, whether the storage
    /// still keeps the connection or not: a connection that ended between the
    /// two writes of a deployed `join_room` is in the room's connections
    /// without the room in its own record. A room that the storage no longer
    /// keeps stays forgotten.
    fn leave_room(
        &self,
        connection_id: &ConnectionId,
        room_id: &RoomId,
    ) -> impl Future<Output = Result<(), StorageFailure>> + Send;

    /// Forgets the connection, and gives it as it was, with its record of
    /// nameplates: `None` when it had already ended. It leaves its room's
    /// connections and its nameplates as they are.
    fn delete_connection(
        &self,
        connection_id: &ConnectionId,
    ) -> impl Future<Output = Result<Option<StoredConnection>, StorageFailure>> + Send;

    /// Adds one to the requests of the connection in `hour`, counted in hours
    /// since the Unix epoch, and gives their count with it. The count of an
    /// hour may be forgotten once it has passed.
    fn count_request(
        &self,
        connection_id: &ConnectionId,
        hour: u64,
    ) -> impl Future<Output = Result<u32, StorageFailure>> + Send;

    /// Adds one to the room messages of the room in `hour`, as
    /// [`RelayStorage::count_request`] counts.
    fn count_room_message(
        &self,
        room_id: &RoomId,
        hour: u64,
    ) -> impl Future<Output = Result<u32, StorageFailure>> + Send;

    /// Reads `nameplate` alone: `None` unless it is open and has not expired
    /// by `now`. It writes nothing.
    fn nameplate(
        &self,
        nameplate: Nameplate,
        now: u64,
    ) -> impl Future<Output = Result<Option<OpenedNameplate>, StorageFailure>> + Send;

    /// Opens `nameplate` for `opener` until `expires_at`, with nobody joined
    /// and no waiting payload, only if it is not open, or has expired by
    /// `now`: `false`, changing nothing, when another connection holds it.
    /// It writes only the nameplate, not the opener's record.
    fn claim_nameplate(
        &self,
        nameplate: Nameplate,
        opener: &ConnectionId,
        expires_at: u64,
        now: u64,
    ) -> impl Future<Output = Result<bool, StorageFailure>> + Send;

    /// Names `nameplate` as the one that the connection opened, in the
    /// connection's record, in place of the one it named, which it gives
    /// back. It writes only the record, and only while the connection has
    /// not ended: [`OpenedNameplateRecording::ConnectionEnded`] otherwise.
    fn record_opened_nameplate(
        &self,
        connection_id: &ConnectionId,
        nameplate: Nameplate,
    ) -> impl Future<Output = Result<OpenedNameplateRecording, StorageFailure>> + Send;

    /// Lets `joiner` join `nameplate`, only if it is open and unexpired by
    /// `now`, nobody has joined it, and `joiner` did not open it. It gives
    /// the payloads that waited for the joiner, which it forgets, or `None`,
    /// changing nothing, when the nameplate cannot be joined. It writes only
    /// the nameplate, not the joiner's record.
    fn join_nameplate(
        &self,
        nameplate: Nameplate,
        joiner: &ConnectionId,
        now: u64,
    ) -> impl Future<Output = Result<Option<Vec<String>>, StorageFailure>> + Send;

    /// Adds `nameplate` to the nameplates that the connection joined, in the
    /// connection's record. It writes only the record, and only while the
    /// connection has not ended
    /// ([`JoinedNameplateRecording::ConnectionEnded`] otherwise) and the
    /// record names fewer than `maximum_joined_nameplates`, that one
    /// included ([`JoinedNameplateRecording::TooMany`] otherwise).
    fn record_joined_nameplate(
        &self,
        connection_id: &ConnectionId,
        nameplate: Nameplate,
        maximum_joined_nameplates: usize,
    ) -> impl Future<Output = Result<JoinedNameplateRecording, StorageFailure>> + Send;

    /// Keeps `payload` of `opener` for the joiner, only if `opener` opened
    /// `nameplate`, nobody has joined it yet, and it keeps fewer than
    /// `maximum_waiting_payloads`.
    fn add_waiting_payload(
        &self,
        nameplate: Nameplate,
        opener: &ConnectionId,
        payload: String,
        maximum_waiting_payloads: usize,
    ) -> impl Future<Output = Result<WaitingPayloadAddition, StorageFailure>> + Send;

    /// Closes `nameplate`, only if `member` opened or joined it and it has
    /// not expired by `now`: once expired, another connection may have
    /// opened it again. It gives the nameplate as it was, to tell its other
    /// connection, or `None`, changing nothing. It writes only the nameplate,
    /// not the records of its connections, which may name it still.
    fn delete_nameplate(
        &self,
        nameplate: Nameplate,
        member: &ConnectionId,
        now: u64,
    ) -> impl Future<Output = Result<Option<OpenedNameplate>, StorageFailure>> + Send;
}
