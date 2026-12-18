//! Reading and writing the table's attributes, which only this function
//! writes.

use std::collections::HashMap;

use aws_sdk_dynamodb::error::DisplayErrorContext;
use aws_sdk_dynamodb::types::AttributeValue;
use cyrano_relay_server::{ConnectionId, StorageFailure};
use cyrano_support_protocol::RoomId;

pub(crate) type TableItem = HashMap<String, AttributeValue>;

/// The partition key, and the sort key.
pub(crate) const PARTITION_KEY: &str = "pk";
pub(crate) const SORT_KEY: &str = "sk";
/// When DynamoDB may delete the item, in seconds since the Unix epoch: the
/// table's time to live. DynamoDB deletes late, so nameplates and rooms also
/// keep their expiry in milliseconds, which reads and conditional writes
/// check themselves.
pub(crate) const EXPIRES_AT: &str = "expiresAt";
pub(crate) const EXPIRES_AT_MILLISECONDS: &str = "expiresAtMilliseconds";
/// How long the table keeps a connection that API Gateway never said had
/// ended: API Gateway ends every connection after 2 hours.
pub(crate) const CONNECTION_LIFETIME: u64 = 3 * 60 * 60 * 1000;

pub(crate) fn string(value: impl Into<String>) -> AttributeValue {
    AttributeValue::S(value.into())
}

pub(crate) fn number(value: u64) -> AttributeValue {
    AttributeValue::N(value.to_string())
}

/// The partition of a connection: its item and its counts of requests.
pub(crate) fn connection_partition(connection_id: &ConnectionId) -> String {
    format!("connection#{connection_id}")
}

/// The key of a connection's item.
pub(crate) fn connection_key(connection_id: &ConnectionId) -> TableItem {
    key(connection_partition(connection_id), "connection".to_owned())
}

/// The partition of a room: its connections and its counts of room messages.
pub(crate) fn room_partition(room_id: &RoomId) -> String {
    format!("room#{room_id}")
}

/// The key of an item.
pub(crate) fn key(partition: String, sort: String) -> TableItem {
    TableItem::from([(PARTITION_KEY.to_owned(), string(partition)), (SORT_KEY.to_owned(), string(sort))])
}

/// The time to live of an item that expires at `milliseconds`.
pub(crate) fn expiry_seconds(milliseconds: u64) -> AttributeValue {
    number(milliseconds.div_ceil(1000))
}

pub(crate) fn read_string<'item>(item: &'item TableItem, name: &str) -> Result<&'item str, StorageFailure> {
    item.get(name).and_then(|value| value.as_s().ok()).map(String::as_str).ok_or_else(|| malformed(name))
}

pub(crate) fn read_number(item: &TableItem, name: &str) -> Result<u64, StorageFailure> {
    item.get(name)
        .and_then(|value| value.as_n().ok())
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| malformed(name))
}

pub(crate) fn malformed(name: &str) -> StorageFailure {
    StorageFailure(format!("an item of the table has no valid {name}"))
}

/// A failed call to DynamoDB, as the storage reports it.
pub(crate) fn failure(operation: &str, error: impl std::error::Error) -> StorageFailure {
    StorageFailure(format!("DynamoDB's {operation}: {}", DisplayErrorContext(error)))
}
