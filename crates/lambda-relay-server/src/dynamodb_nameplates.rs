use aws_sdk_dynamodb::operation::update_item::UpdateItemError;
use aws_sdk_dynamodb::types::{AttributeValue, ReturnValue, ReturnValuesOnConditionCheckFailure};
use cyrano_relay_server::{ConnectionId, OpenedNameplate, StorageFailure, WaitingPayloadAddition};
use cyrano_support_protocol::Nameplate;

use crate::attributes::{
    EXPIRES_AT, EXPIRES_AT_MILLISECONDS, PARTITION_KEY, TableItem, expiry_seconds, failure, key, malformed, number,
    read_number, read_string, string,
};
use crate::dynamodb_relay_storage::DynamoDbRelayStorage;

/// The sort key of a nameplate's item, alone in its partition.
const NAMEPLATE: &str = "nameplate";
const OPENER: &str = "opener";
const JOINER: &str = "joiner";
const WAITING_PAYLOADS: &str = "waitingPayloads";

/// The key of a nameplate's item: `nameplate#007`, `nameplate`. Every call
/// on a nameplate names this one item: none lists them.
fn nameplate_key(nameplate: Nameplate) -> TableItem {
    key(format!("nameplate#{nameplate}"), NAMEPLATE.to_owned())
}

impl DynamoDbRelayStorage {
    /// One strongly consistent GetItem of the nameplate's item.
    pub(crate) async fn nameplate_in_table(
        &self,
        nameplate: Nameplate,
        now: u64,
    ) -> Result<Option<OpenedNameplate>, StorageFailure> {
        let get = self.client.get_item().table_name(&self.table_name).set_key(Some(nameplate_key(nameplate)));
        let output =
            get.consistent_read(true).send().await.map_err(|error| failure("GetItem of a nameplate", error))?;
        let Some(item) = output.item else {
            return Ok(None);
        };
        // DynamoDB deletes expired items days late: the expiry decides.
        if read_number(&item, EXPIRES_AT_MILLISECONDS)? <= now {
            return Ok(None);
        }
        read_opened_nameplate(nameplate, &item).map(Some)
    }

    /// One conditional PutItem, which replaces the whole item: an expired
    /// one loses its joiner and its waiting payloads with it.
    pub(crate) async fn claim_nameplate_in_table(
        &self,
        nameplate: Nameplate,
        opener: &ConnectionId,
        expires_at: u64,
        now: u64,
    ) -> Result<bool, StorageFailure> {
        let mut item = nameplate_key(nameplate);
        item.insert(OPENER.to_owned(), string(opener.0.clone()));
        item.insert(EXPIRES_AT_MILLISECONDS.to_owned(), number(expires_at));
        item.insert(EXPIRES_AT.to_owned(), expiry_seconds(expires_at));
        let put = self
            .client
            .put_item()
            .table_name(&self.table_name)
            .set_item(Some(item))
            // Refuses a nameplate that another connection holds, unexpired.
            .condition_expression("attribute_not_exists(#pk) OR #expiresAt <= :now")
            .expression_attribute_names("#pk", PARTITION_KEY)
            .expression_attribute_names("#expiresAt", EXPIRES_AT_MILLISECONDS)
            .expression_attribute_values(":now", number(now));
        match put.send().await {
            Ok(_) => Ok(true),
            Err(error)
                if error.as_service_error().is_some_and(|error| error.is_conditional_check_failed_exception()) =>
            {
                Ok(false)
            }
            Err(error) => Err(failure("PutItem of a nameplate", error)),
        }
    }

    /// One conditional UpdateItem, which gives the item as it was.
    pub(crate) async fn join_nameplate_in_table(
        &self,
        nameplate: Nameplate,
        joiner: &ConnectionId,
        now: u64,
    ) -> Result<Option<Vec<String>>, StorageFailure> {
        let update = self
            .client
            .update_item()
            .table_name(&self.table_name)
            .set_key(Some(nameplate_key(nameplate)))
            .update_expression("SET #joiner = :joiner REMOVE #waitingPayloads")
            // Refuses a nameplate that is not open, that someone joined, that
            // the joiner opened, or that has expired.
            .condition_expression(
                "attribute_exists(#pk) AND attribute_not_exists(#joiner) AND #opener <> :joiner AND #expiresAt > :now",
            )
            .expression_attribute_names("#pk", PARTITION_KEY)
            .expression_attribute_names("#joiner", JOINER)
            .expression_attribute_names("#opener", OPENER)
            .expression_attribute_names("#waitingPayloads", WAITING_PAYLOADS)
            .expression_attribute_names("#expiresAt", EXPIRES_AT_MILLISECONDS)
            .expression_attribute_values(":joiner", string(joiner.0.clone()))
            .expression_attribute_values(":now", number(now))
            .return_values(ReturnValue::AllOld);
        let output = match update.send().await {
            Ok(output) => output,
            Err(error)
                if error.as_service_error().is_some_and(|error| error.is_conditional_check_failed_exception()) =>
            {
                return Ok(None);
            }
            Err(error) => return Err(failure("UpdateItem of a nameplate's joiner", error)),
        };
        let Some(old_item) = output.attributes else {
            return Ok(Some(Vec::new()));
        };
        read_waiting_payloads(&old_item).map(Some)
    }

    /// One conditional UpdateItem, which gives the item as it was when its
    /// condition refuses it.
    pub(crate) async fn add_waiting_payload_in_table(
        &self,
        nameplate: Nameplate,
        opener: &ConnectionId,
        payload: String,
        maximum_waiting_payloads: usize,
    ) -> Result<WaitingPayloadAddition, StorageFailure> {
        let update = self
            .client
            .update_item()
            .table_name(&self.table_name)
            .set_key(Some(nameplate_key(nameplate)))
            .update_expression("SET #waitingPayloads = list_append(if_not_exists(#waitingPayloads, :none), :payload)")
            // Refuses a nameplate that is not the opener's (closed ones
            // included: a missing opener differs), that someone joined, or
            // that keeps as many payloads as it may.
            .condition_expression(
                "#opener = :opener AND attribute_not_exists(#joiner) \
                 AND (attribute_not_exists(#waitingPayloads) OR size(#waitingPayloads) < :maximum)",
            )
            .expression_attribute_names("#waitingPayloads", WAITING_PAYLOADS)
            .expression_attribute_names("#opener", OPENER)
            .expression_attribute_names("#joiner", JOINER)
            .expression_attribute_values(":none", AttributeValue::L(Vec::new()))
            .expression_attribute_values(":payload", AttributeValue::L(vec![string(payload)]))
            .expression_attribute_values(":opener", string(opener.0.clone()))
            .expression_attribute_values(":maximum", number(maximum_waiting_payloads as u64))
            .return_values_on_condition_check_failure(ReturnValuesOnConditionCheckFailure::AllOld);
        let error = match update.send().await {
            Ok(_) => return Ok(WaitingPayloadAddition::Kept),
            Err(error) => error,
        };
        let Some(UpdateItemError::ConditionalCheckFailedException(conditional_check_failed)) = error.as_service_error()
        else {
            return Err(failure("UpdateItem of a nameplate's payloads", error));
        };
        // The item as it was tells which part of the condition failed.
        let waiting = conditional_check_failed.item().is_some_and(|item| {
            item.get(OPENER).and_then(|value| value.as_s().ok()) == Some(&opener.0) && !item.contains_key(JOINER)
        });
        Ok(if waiting { WaitingPayloadAddition::TooMany } else { WaitingPayloadAddition::NotWaiting })
    }

    /// One conditional DeleteItem, which gives the item as it was.
    pub(crate) async fn delete_nameplate_in_table(
        &self,
        nameplate: Nameplate,
        member: &ConnectionId,
        now: u64,
    ) -> Result<Option<OpenedNameplate>, StorageFailure> {
        let delete = self
            .client
            .delete_item()
            .table_name(&self.table_name)
            .set_key(Some(nameplate_key(nameplate)))
            // Refuses a nameplate that `member` neither opened nor joined
            // (closed ones included: a missing opener or joiner differs), and
            // one that has expired, which another connection may claim.
            .condition_expression("(#opener = :member OR #joiner = :member) AND #expiresAt > :now")
            .expression_attribute_names("#opener", OPENER)
            .expression_attribute_names("#joiner", JOINER)
            .expression_attribute_names("#expiresAt", EXPIRES_AT_MILLISECONDS)
            .expression_attribute_values(":member", string(member.0.clone()))
            .expression_attribute_values(":now", number(now))
            .return_values(ReturnValue::AllOld);
        let output = match delete.send().await {
            Ok(output) => output,
            Err(error)
                if error.as_service_error().is_some_and(|error| error.is_conditional_check_failed_exception()) =>
            {
                return Ok(None);
            }
            Err(error) => return Err(failure("DeleteItem of a nameplate", error)),
        };
        // The condition held, so the item existed and DynamoDB gives it.
        let old_item = output.attributes.ok_or_else(|| malformed(OPENER))?;
        read_opened_nameplate(nameplate, &old_item).map(Some)
    }
}

/// The nameplate of an item that has not expired.
fn read_opened_nameplate(nameplate: Nameplate, item: &TableItem) -> Result<OpenedNameplate, StorageFailure> {
    let joiner = match item.get(JOINER) {
        Some(_) => Some(ConnectionId(read_string(item, JOINER)?.to_owned())),
        None => None,
    };
    Ok(OpenedNameplate {
        nameplate,
        opener: ConnectionId(read_string(item, OPENER)?.to_owned()),
        joiner,
        waiting_payload_count: read_waiting_payloads(item)?.len(),
    })
}

/// The payloads that wait for the joiner: none while the item has no list.
fn read_waiting_payloads(item: &TableItem) -> Result<Vec<String>, StorageFailure> {
    let Some(waiting_payloads) = item.get(WAITING_PAYLOADS) else {
        return Ok(Vec::new());
    };
    let waiting_payloads = waiting_payloads.as_l().map_err(|_| malformed(WAITING_PAYLOADS))?;
    waiting_payloads.iter().map(|payload| payload.as_s().cloned().map_err(|_| malformed(WAITING_PAYLOADS))).collect()
}
