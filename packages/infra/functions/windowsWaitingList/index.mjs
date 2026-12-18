// The Windows waiting list's sign-up function, behind the site's distribution
// at `/api/windows-waiting-list`: it saves each sign-up in the DynamoDB table
// that `WINDOWS_WAITING_LIST_TABLE_NAME` names, until the next digest. Lambda's
// Node.js runtime provides the AWS SDK.
import { DynamoDBClient, PutItemCommand } from "@aws-sdk/client-dynamodb";
import handleWindowsWaitingListRequest from "./handleWindowsWaitingListRequest.mjs";

const dynamoDbClient = new DynamoDBClient({});

/**
 * How long a sign-up may wait for a digest before DynamoDB deletes it: should
 * the digest fail for a month, the addresses go rather than stay.
 */
const longestWaitSeconds = 30 * 24 * 60 * 60;

/** @param {import("./handleWindowsWaitingListRequest.mjs").FunctionUrlEvent} event */
export function handler(event) {
  return handleWindowsWaitingListRequest(event, async ({ email, language }) => {
    const now = new Date();
    // A second sign-up of the same address replaces the first.
    await dynamoDbClient.send(
      new PutItemCommand({
        TableName: process.env["WINDOWS_WAITING_LIST_TABLE_NAME"],
        Item: {
          email: { S: email },
          language: { S: language },
          signedUpAt: { S: now.toISOString() },
          expiresAt: {
            N: String(Math.floor(now.getTime() / 1000) + longestWaitSeconds),
          },
        },
      }),
    );
  });
}
