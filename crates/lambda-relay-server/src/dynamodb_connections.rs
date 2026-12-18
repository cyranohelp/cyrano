use aws_sdk_dynamodb::operation::update_item::UpdateItemError;
use aws_sdk_dynamodb::types::{AttributeValue, ReturnValue, ReturnValuesOnConditionCheckFailure};
use cyrano_relay_server::{
    ConnectionId, JoinedNameplateRecording, OpenedNameplateRecording, StorageFailure, StoredConnection,
};
use cyrano_support_protocol::{Nameplate, RoomId};

use crate::attributes::{
    CONNECTION_LIFETIME, EXPIRES_AT, PARTITION_KEY, TableItem, connection_key, connection_partition, expiry_seconds,
    failure, key, malformed, number, read_number, read_string, string,
};
use crate::dynamodb_relay_storage::DynamoDbRelayStorage;

pub(crate) const ROOM: &str = "room";
/// The connection's record of the nameplate it opened last, a string.
const OPENED_NAMEPLATE: &str = "openedNameplate";
/// The connection's record of the nameplates it joined, a string set of at
/// most the server's maximum of three-byte nameplates.
const JOINED_NAMEPLATES: &str = "joinedNameplates";
const COUNT: &str = "count";

impl DynamoDbRelayStorage {
    pub(crate) async fn put_connection_in_table(
        &self,
        connection_id: &ConnectionId,
        now: u64,
    ) -> Result<(), StorageFailure> {
        let mut item = connection_key(connection_id);
        item.insert(EXPIRES_AT.to_owned(), expiry_seconds(now + CONNECTION_LIFETIME));
        let put = self.client.put_item().table_name(&self.table_name).set_item(Some(item));
        put.send().await.map_err(|error| failure("PutItem of a connection", error))?;
        Ok(())
    }

    /// One strongly consistent GetItem of the connection's item.
    pub(crate) async fn connection_in_table(
        &self,
        connection_id: &ConnectionId,
    ) -> Result<Option<StoredConnection>, StorageFailure> {
        let get = self.client.get_item().table_name(&self.table_name).set_key(Some(connection_key(connection_id)));
        let output =
            get.consistent_read(true).send().await.map_err(|error| failure("GetItem of a connection", error))?;
        output.item.as_ref().map(read_stored_connection).transpose()
    }

    /// One DeleteItem of the connection's item, which gives it as it was.
    pub(crate) async fn delete_connection_in_table(
        &self,
        connection_id: &ConnectionId,
    ) -> Result<Option<StoredConnection>, StorageFailure> {
        let delete =
            self.client.delete_item().table_name(&self.table_name).set_key(Some(connection_key(connection_id)));
        let output = delete
            .return_values(ReturnValue::AllOld)
            .send()
            .await
            .map_err(|error| failure("DeleteItem of a connection", error))?;
        output.attributes.as_ref().map(read_stored_connection).transpose()
    }

    /// One conditional UpdateItem of the connection's item, which gives it
    /// as it was.
    pub(crate) async fn record_opened_nameplate_in_table(
        &self,
        connection_id: &ConnectionId,
        nameplate: Nameplate,
    ) -> Result<OpenedNameplateRecording, StorageFailure> {
        let update = self
            .client
            .update_item()
            .table_name(&self.table_name)
            .set_key(Some(connection_key(connection_id)))
            .update_expression("SET #openedNameplate = :nameplate")
            // Refuses a connection that has ended, whose item would
            // otherwise come back without its expiry.
            .condition_expression("attribute_exists(#pk)")
            .expression_attribute_names("#pk", PARTITION_KEY)
            .expression_attribute_names("#openedNameplate", OPENED_NAMEPLATE)
            .expression_attribute_values(":nameplate", string(nameplate.to_string()))
            .return_values(ReturnValue::AllOld);
        let output = match update.send().await {
            Ok(output) => output,
            Err(error)
                if error.as_service_error().is_some_and(|error| error.is_conditional_check_failed_exception()) =>
            {
                return Ok(OpenedNameplateRecording::ConnectionEnded);
            }
            Err(error) => return Err(failure("UpdateItem of a connection's opened nameplate", error)),
        };
        let replaced_nameplate = match output.attributes {
            Some(old_item) => read_stored_connection(&old_item)?.opened_nameplate,
            None => None,
        };
        Ok(OpenedNameplateRecording::Recorded { replaced_nameplate })
    }

    /// One conditional UpdateItem of the connection's item, which gives it
    /// as it was when its condition refuses it.
    pub(crate) async fn record_joined_nameplate_in_table(
        &self,
        connection_id: &ConnectionId,
        nameplate: Nameplate,
        maximum_joined_nameplates: usize,
    ) -> Result<JoinedNameplateRecording, StorageFailure> {
        let update = self
            .client
            .update_item()
            .table_name(&self.table_name)
            .set_key(Some(connection_key(connection_id)))
            .update_expression("ADD #joinedNameplates :nameplate")
            // Refuses a connection that has ended, whose item would
            // otherwise come back without its expiry, and a record that names
            // as many joined nameplates as it may, that one included.
            .condition_expression(
                "attribute_exists(#pk) AND (attribute_not_exists(#joinedNameplates) OR size(#joinedNameplates) < :maximum)",
            )
            .expression_attribute_names("#pk", PARTITION_KEY)
            .expression_attribute_names("#joinedNameplates", JOINED_NAMEPLATES)
            .expression_attribute_values(":nameplate", AttributeValue::Ss(vec![nameplate.to_string()]))
            .expression_attribute_values(":maximum", number(maximum_joined_nameplates as u64))
            .return_values_on_condition_check_failure(ReturnValuesOnConditionCheckFailure::AllOld);
        let error = match update.send().await {
            Ok(_) => return Ok(JoinedNameplateRecording::Recorded),
            Err(error) => error,
        };
        let Some(UpdateItemError::ConditionalCheckFailedException(conditional_check_failed)) = error.as_service_error()
        else {
            return Err(failure("UpdateItem of a connection's joined nameplates", error));
        };
        // The item as it was tells which part of the condition failed: with
        // no item, the connection has ended.
        Ok(match conditional_check_failed.item() {
            Some(_) => JoinedNameplateRecording::TooMany,
            None => JoinedNameplateRecording::ConnectionEnded,
        })
    }

    pub(crate) async fn count_request_in_table(
        &self,
        connection_id: &ConnectionId,
        hour: u64,
    ) -> Result<u32, StorageFailure> {
        self.add_to_count(connection_partition(connection_id), format!("requests#{hour}"), hour).await
    }

    /// Adds one to the count of `partition` and `sort_key`, which expires
    /// once `hour` has passed, and gives the count.
    pub(crate) async fn add_to_count(
        &self,
        partition: String,
        sort_key: String,
        hour: u64,
    ) -> Result<u32, StorageFailure> {
        let hour_end = (hour + 1) * 60 * 60 * 1000;
        let update = self
            .client
            .update_item()
            .table_name(&self.table_name)
            .set_key(Some(key(partition, sort_key)))
            .update_expression("ADD #count :one SET #expiresAt = :expiresAt")
            .expression_attribute_names("#count", COUNT)
            .expression_attribute_names("#expiresAt", EXPIRES_AT)
            .expression_attribute_values(":one", number(1))
            .expression_attribute_values(":expiresAt", expiry_seconds(hour_end))
            .return_values(ReturnValue::UpdatedNew);
        let output = update.send().await.map_err(|error| failure("UpdateItem of a count", error))?;
        let count = read_number(&output.attributes.unwrap_or_default(), COUNT)?;
        Ok(u32::try_from(count).unwrap_or(u32::MAX))
    }
}

/// The connection of its item: its room, if it joined one, and its record of
/// nameplates, which has neither attribute until it opens or joins one.
fn read_stored_connection(item: &TableItem) -> Result<StoredConnection, StorageFailure> {
    let room_id = match item.get(ROOM) {
        Some(_) => Some(RoomId::from_text(read_string(item, ROOM)?).ok_or_else(|| malformed(ROOM))?),
        None => None,
    };
    let opened_nameplate = match item.get(OPENED_NAMEPLATE) {
        Some(_) => Some(read_nameplate(read_string(item, OPENED_NAMEPLATE)?, OPENED_NAMEPLATE)?),
        None => None,
    };
    let joined_nameplates = match item.get(JOINED_NAMEPLATES) {
        Some(value) => {
            let joined_nameplates = value.as_ss().map_err(|_| malformed(JOINED_NAMEPLATES))?;
            let joined_nameplates = joined_nameplates.iter().map(|text| read_nameplate(text, JOINED_NAMEPLATES));
            joined_nameplates.collect::<Result<Vec<_>, _>>()?
        }
        // The set appears with the first nameplate that it joins.
        None => Vec::new(),
    };
    Ok(StoredConnection { room_id, opened_nameplate, joined_nameplates })
}

fn read_nameplate(text: &str, name: &str) -> Result<Nameplate, StorageFailure> {
    Nameplate::from_text(text).ok_or_else(|| malformed(name))
}
