use aws_sdk_dynamodb::types::AttributeValue;
use cyrano_relay_server::{ConnectionId, RoomJoin, StorageFailure};
use cyrano_support_protocol::RoomId;

use crate::attributes::{
    EXPIRES_AT, EXPIRES_AT_MILLISECONDS, PARTITION_KEY, TableItem, connection_key, expiry_seconds, failure, key,
    malformed, number, room_partition, string,
};
use crate::dynamodb_connections::ROOM;
use crate::dynamodb_relay_storage::DynamoDbRelayStorage;

const CONNECTIONS: &str = "connections";

fn room_connections_key(room_id: &RoomId) -> TableItem {
    key(room_partition(room_id), CONNECTIONS.to_owned())
}

impl DynamoDbRelayStorage {
    /// Notes the room in the connection's item, unless it has one, then adds
    /// the connection to the room's set, unless it is full: a room that has
    /// expired takes the connection alone in place of its set, and a full
    /// one that has not takes the room back from the connection's item. Each
    /// write is one conditional UpdateItem.
    pub(crate) async fn join_room_in_table(
        &self,
        connection_id: &ConnectionId,
        room_id: RoomId,
        maximum_connections: usize,
        expires_at: u64,
        now: u64,
    ) -> Result<RoomJoin, StorageFailure> {
        let update = self
            .client
            .update_item()
            .table_name(&self.table_name)
            .set_key(Some(connection_key(connection_id)))
            .update_expression("SET #room = :room")
            .condition_expression("attribute_exists(#pk) AND attribute_not_exists(#room)")
            .expression_attribute_names("#pk", PARTITION_KEY)
            .expression_attribute_names("#room", ROOM)
            .expression_attribute_values(":room", string(room_id.to_string()));
        match update.send().await {
            Ok(_) => {}
            Err(error)
                if error.as_service_error().is_some_and(|error| error.is_conditional_check_failed_exception()) =>
            {
                return Ok(RoomJoin::AlreadyInRoom);
            }
            Err(error) => return Err(failure("UpdateItem of a connection's room", error)),
        }
        // The second addition is for the join that finds the room expired
        // while another replaces its set: the room is then neither.
        if self.add_room_connection(connection_id, &room_id, maximum_connections, expires_at, now).await?
            || self.replace_expired_room_connections(connection_id, &room_id, expires_at, now).await?
            || self.add_room_connection(connection_id, &room_id, maximum_connections, expires_at, now).await?
        {
            return Ok(RoomJoin::Joined);
        }
        // Only while the connection's item exists: one that ended meanwhile
        // would otherwise come back without its expiry.
        let update = self
            .client
            .update_item()
            .table_name(&self.table_name)
            .set_key(Some(connection_key(connection_id)))
            .update_expression("REMOVE #room")
            .condition_expression("attribute_exists(#pk)")
            .expression_attribute_names("#pk", PARTITION_KEY)
            .expression_attribute_names("#room", ROOM);
        match update.send().await {
            Ok(_) => Ok(RoomJoin::Full),
            Err(error)
                if error.as_service_error().is_some_and(|error| error.is_conditional_check_failed_exception()) =>
            {
                Ok(RoomJoin::Full)
            }
            Err(error) => Err(failure("UpdateItem of a connection's room", error)),
        }
    }

    /// Adds the connection to the room's set, and keeps the room until
    /// `expires_at`, unless the set is full or the room has expired by
    /// `now`: `false`, changing nothing, then.
    async fn add_room_connection(
        &self,
        connection_id: &ConnectionId,
        room_id: &RoomId,
        maximum_connections: usize,
        expires_at: u64,
        now: u64,
    ) -> Result<bool, StorageFailure> {
        let update = self
            .client
            .update_item()
            .table_name(&self.table_name)
            .set_key(Some(room_connections_key(room_id)))
            .update_expression(
                "ADD #connections :connection SET #expiresAt = :expiresAt, \
                 #expiresAtMilliseconds = :expiresAtMilliseconds",
            )
            .condition_expression(
                "(attribute_not_exists(#connections) OR size(#connections) < :maximum) \
                 AND (attribute_not_exists(#expiresAtMilliseconds) OR #expiresAtMilliseconds > :now)",
            )
            .expression_attribute_names("#connections", CONNECTIONS)
            .expression_attribute_names("#expiresAt", EXPIRES_AT)
            .expression_attribute_names("#expiresAtMilliseconds", EXPIRES_AT_MILLISECONDS)
            .expression_attribute_values(":connection", AttributeValue::Ss(vec![connection_id.0.clone()]))
            .expression_attribute_values(":expiresAt", expiry_seconds(expires_at))
            .expression_attribute_values(":expiresAtMilliseconds", number(expires_at))
            .expression_attribute_values(":maximum", number(maximum_connections as u64))
            .expression_attribute_values(":now", number(now));
        match update.send().await {
            Ok(_) => Ok(true),
            Err(error)
                if error.as_service_error().is_some_and(|error| error.is_conditional_check_failed_exception()) =>
            {
                Ok(false)
            }
            Err(error) => Err(failure("UpdateItem of a room's connections", error)),
        }
    }

    /// Makes the connection the only one of the room's set, and keeps the
    /// room until `expires_at`, only if the room has expired by `now`, or
    /// DynamoDB deleted its item since the addition was refused: `false`,
    /// changing nothing, otherwise. API Gateway has ended every connection of
    /// an expired room, though their ends never reached the server, and
    /// DynamoDB deletes its item late. A concurrent join that replaced the
    /// set first renewed the room: this one then finds it unexpired.
    async fn replace_expired_room_connections(
        &self,
        connection_id: &ConnectionId,
        room_id: &RoomId,
        expires_at: u64,
        now: u64,
    ) -> Result<bool, StorageFailure> {
        let update = self
            .client
            .update_item()
            .table_name(&self.table_name)
            .set_key(Some(room_connections_key(room_id)))
            .update_expression(
                "SET #connections = :connection, #expiresAt = :expiresAt, \
                 #expiresAtMilliseconds = :expiresAtMilliseconds",
            )
            .condition_expression("attribute_not_exists(#pk) OR #expiresAtMilliseconds <= :now")
            .expression_attribute_names("#pk", PARTITION_KEY)
            .expression_attribute_names("#connections", CONNECTIONS)
            .expression_attribute_names("#expiresAt", EXPIRES_AT)
            .expression_attribute_names("#expiresAtMilliseconds", EXPIRES_AT_MILLISECONDS)
            .expression_attribute_values(":connection", AttributeValue::Ss(vec![connection_id.0.clone()]))
            .expression_attribute_values(":expiresAt", expiry_seconds(expires_at))
            .expression_attribute_values(":expiresAtMilliseconds", number(expires_at))
            .expression_attribute_values(":now", number(now));
        match update.send().await {
            Ok(_) => Ok(true),
            Err(error)
                if error.as_service_error().is_some_and(|error| error.is_conditional_check_failed_exception()) =>
            {
                Ok(false)
            }
            Err(error) => Err(failure("UpdateItem of a room's connections", error)),
        }
    }

    pub(crate) async fn room_connections_in_table(
        &self,
        room_id: &RoomId,
    ) -> Result<Vec<ConnectionId>, StorageFailure> {
        let get = self.client.get_item().table_name(&self.table_name).set_key(Some(room_connections_key(room_id)));
        let output = get
            .consistent_read(true)
            .send()
            .await
            .map_err(|error| failure("GetItem of a room's connections", error))?;
        // The set disappears with its last connection.
        let Some(connections) = output.item.as_ref().and_then(|item| item.get(CONNECTIONS)) else {
            return Ok(Vec::new());
        };
        let connections = connections.as_ss().map_err(|_| malformed(CONNECTIONS))?;
        Ok(connections.iter().map(|connection_id| ConnectionId(connection_id.clone())).collect())
    }

    pub(crate) async fn remove_room_connection(
        &self,
        connection_id: &ConnectionId,
        room_id: &RoomId,
    ) -> Result<(), StorageFailure> {
        let update = self
            .client
            .update_item()
            .table_name(&self.table_name)
            .set_key(Some(room_connections_key(room_id)))
            .update_expression("DELETE #connections :connection")
            // Only while the room's item exists: one that expired meanwhile
            // would otherwise come back without its expiry.
            .condition_expression("attribute_exists(#pk)")
            .expression_attribute_names("#pk", PARTITION_KEY)
            .expression_attribute_names("#connections", CONNECTIONS)
            .expression_attribute_values(":connection", AttributeValue::Ss(vec![connection_id.0.clone()]));
        match update.send().await {
            Ok(_) => Ok(()),
            Err(error)
                if error.as_service_error().is_some_and(|error| error.is_conditional_check_failed_exception()) =>
            {
                Ok(())
            }
            Err(error) => Err(failure("UpdateItem of a room's connections", error)),
        }
    }

    pub(crate) async fn count_room_message_in_table(&self, room_id: &RoomId, hour: u64) -> Result<u32, StorageFailure> {
        self.add_to_count(room_partition(room_id), format!("messages#{hour}"), hour).await
    }
}
