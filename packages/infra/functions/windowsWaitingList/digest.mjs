// The Windows waiting list's digest function, which a schedule runs once a
// day: it emails the sign-ups of the table that
// `WINDOWS_WAITING_LIST_TABLE_NAME` names through the SNS topic that
// `WINDOWS_WAITING_LIST_TOPIC_ARN` names, and deletes them. Lambda's Node.js
// runtime provides the AWS SDK.
import {
  BatchWriteItemCommand,
  DynamoDBClient,
  ScanCommand,
} from "@aws-sdk/client-dynamodb";
import {
  GetTopicAttributesCommand,
  PublishCommand,
  SNSClient,
} from "@aws-sdk/client-sns";
import sendWindowsWaitingListDigest from "./sendWindowsWaitingListDigest.mjs";

const dynamoDbClient = new DynamoDBClient({});
const snsClient = new SNSClient({});
const tableName = process.env["WINDOWS_WAITING_LIST_TABLE_NAME"];
const topicArn = process.env["WINDOWS_WAITING_LIST_TOPIC_ARN"];

/** DynamoDB's most deletions in one batch. */
const mostDeletionsPerBatch = 25;

export function handler() {
  return sendWindowsWaitingListDigest(
    {
      listSignUps: async (limit) => {
        /** @type {import("./sendWindowsWaitingListDigest.mjs").SavedWindowsWaitingListSignUp[]} */
        const signUps = [];
        /**
         * @type {Record<string, import("@aws-sdk/client-dynamodb").AttributeValue>
         *   | undefined}
         */
        let exclusiveStartKey;
        do {
          const { Items, LastEvaluatedKey } = await dynamoDbClient.send(
            new ScanCommand({
              TableName: tableName,
              Limit: limit - signUps.length,
              ExclusiveStartKey: exclusiveStartKey,
            }),
          );
          for (const item of Items ?? []) {
            signUps.push({
              email: item["email"]?.S ?? "",
              language: item["language"]?.S ?? "unknown",
              signedUpAt: item["signedUpAt"]?.S ?? "",
            });
          }
          exclusiveStartKey = LastEvaluatedKey;
        } while (exclusiveStartKey !== undefined && signUps.length < limit);
        return signUps;
      },
      deleteSignUps: async (emails) => {
        for (
          let start = 0;
          start < emails.length;
          start += mostDeletionsPerBatch
        ) {
          /**
           * @type {Record<
           *       string,
           *       import("@aws-sdk/client-dynamodb").WriteRequest[]
           *     >
           *   | undefined}
           */
          let requestItems = {
            [String(tableName)]: emails
              .slice(start, start + mostDeletionsPerBatch)
              .map((email) => ({
                DeleteRequest: { Key: { email: { S: email } } },
              })),
          };
          // DynamoDB may leave some deletions for a second request when it is
          // busy; any it still leaves are sent again in tomorrow's digest.
          for (let attempt = 0; attempt < 3 && requestItems; attempt += 1) {
            const { UnprocessedItems } = await dynamoDbClient.send(
              new BatchWriteItemCommand({ RequestItems: requestItems }),
            );
            requestItems =
              UnprocessedItems && Object.keys(UnprocessedItems).length > 0
                ? UnprocessedItems
                : undefined;
          }
        }
      },
    },
    {
      hasConfirmedRecipient: async () => {
        const { Attributes } = await snsClient.send(
          new GetTopicAttributesCommand({ TopicArn: topicArn }),
        );
        return Number(Attributes?.["SubscriptionsConfirmed"] ?? "0") > 0;
      },
      publishDigest: async (subject, message) => {
        await snsClient.send(
          new PublishCommand({
            TopicArn: topicArn,
            Subject: subject,
            Message: message,
          }),
        );
      },
    },
  );
}
