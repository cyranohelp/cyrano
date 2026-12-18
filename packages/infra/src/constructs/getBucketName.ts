import { Stack } from "aws-cdk-lib";
import type { Construct } from "constructs";
import stageName from "../stageName.ts";

/**
 * Names a bucket after the stage and its purpose. The account ID keeps the name
 * unique across all of S3.
 */
export default function getBucketName(
  scope: Construct,
  purpose: string,
): string {
  return `cyrano-${stageName}-${purpose}-${Stack.of(scope).account}`;
}
