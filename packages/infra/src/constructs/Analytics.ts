import { Duration, RemovalPolicy, Stack } from "aws-cdk-lib";
import { CfnWorkGroup } from "aws-cdk-lib/aws-athena";
import { CfnDatabase } from "aws-cdk-lib/aws-glue";
import type { CfnTable } from "aws-cdk-lib/aws-glue";
import { PolicyStatement, ServicePrincipal } from "aws-cdk-lib/aws-iam";
import {
  BlockPublicAccess,
  Bucket,
  BucketEncryption,
} from "aws-cdk-lib/aws-s3";
import { Construct } from "constructs";
import stageName from "../stageName.ts";
import createDailyParquetTable from "./createDailyParquetTable.ts";
import getBucketName from "./getBucketName.ts";

/**
 * How long the analytics bucket keeps what it holds. The privacy policy states
 * it, for the site's requests: change them together.
 */
const analyticsRetention = Duration.days(365);

const siteRequestsPrefix = "site-requests";

/**
 * The columns of a site request, as CloudFront writes the fields of
 * `CyranoSiteRequestsStack.ts` in Parquet: every one a string.
 */
const siteRequestColumns: CfnTable.ColumnProperty[] = [
  "date",
  "time",
  "cs_method",
  "cs_uri_stem",
  "sc_status",
  "sc_bytes",
  "cs_referer",
  "cs_user_agent",
  "c_country",
  "x_edge_result_type",
].map((name) => ({ name, type: "string" }));

/**
 * Analytics: the site's requests, in Parquet in the analytics bucket, by day,
 * as a table of the analytics database, which Athena queries in the analytics
 * workgroup. CloudFront delivers them itself, from `CyranoSiteRequestsStack`.
 */
export default class Analytics extends Construct {
  bucket: Bucket;
  databaseName: string;
  workGroupName: string;
  /** Where CloudFront's delivery writes the site's requests. */
  siteRequestsDestinationArn: string;

  constructor(scope: Construct, id: string) {
    super(scope, id);
    const { account } = Stack.of(this);
    this.bucket = new Bucket(this, "Bucket", {
      bucketName: getBucketName(this, "analytics"),
      blockPublicAccess: BlockPublicAccess.BLOCK_ALL,
      encryption: BucketEncryption.S3_MANAGED,
      enforceSSL: true,
      lifecycleRules: [
        { expiration: analyticsRetention },
        // Athena's results are copies of what a query read.
        { prefix: "query-results/", expiration: Duration.days(1) },
      ],
      removalPolicy: RemovalPolicy.RETAIN,
    });
    this.databaseName = `cyrano_${stageName}_analytics`;
    const database = new CfnDatabase(this, "Database", {
      catalogId: account,
      databaseInput: { name: this.databaseName },
    });

    createDailyParquetTable(this, "SiteRequestsTable", {
      database,
      name: "site_requests",
      bucket: this.bucket,
      prefix: siteRequestsPrefix,
      columns: siteRequestColumns,
    });
    // With a prefix, the delivery writes under it rather than under
    // `AWSLogs/<account>/CloudFront/`.
    this.siteRequestsDestinationArn = `${this.bucket.bucketArn}/${siteRequestsPrefix}`;
    // The statement CloudWatch Logs would otherwise add by itself when the
    // delivery is created, and the next deployment of this policy remove.
    this.bucket.addToResourcePolicy(
      new PolicyStatement({
        principals: [new ServicePrincipal("delivery.logs.amazonaws.com")],
        actions: ["s3:PutObject"],
        resources: [this.bucket.arnForObjects(`${siteRequestsPrefix}/*`)],
        conditions: {
          StringEquals: {
            "s3:x-amz-acl": "bucket-owner-full-control",
            "aws:SourceAccount": account,
          },
          // CloudFront's deliveries are made from us-east-1 only.
          ArnLike: {
            "aws:SourceArn": `arn:aws:logs:us-east-1:${account}:delivery-source:*`,
          },
        },
      }),
    );

    this.workGroupName = `cyrano-${stageName}-analytics`;
    new CfnWorkGroup(this, "WorkGroup", {
      name: this.workGroupName,
      recursiveDeleteOption: true,
      workGroupConfiguration: {
        enforceWorkGroupConfiguration: true,
        resultConfiguration: {
          outputLocation: `s3://${this.bucket.bucketName}/query-results/`,
        },
      },
    });
  }
}
