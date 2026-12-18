import { Stack } from "aws-cdk-lib";
import type { StackProps } from "aws-cdk-lib";
import type { IDistribution } from "aws-cdk-lib/aws-cloudfront";
import {
  CfnDelivery,
  CfnDeliveryDestination,
  CfnDeliverySource,
} from "aws-cdk-lib/aws-logs";
import type { Construct } from "constructs";
import stageName from "./stageName.ts";

interface Props extends StackProps {
  siteDistribution: IDistribution;
  /**
   * The analytics bucket and its prefix, in the stage's region: the delivery
   * writes across regions.
   */
  siteRequestsDestinationArn: string;
}

/**
 * The fields of the site's requests: what counts the visits of each page and
 * the downloads of each installer, by referrer, country and operating system.
 * Never the client's IP address (`c-ip`, `x-forwarded-for`) or port, its
 * cookies, the query string, its network (`asn`) or its connection's ID, which
 * tell one person from another or link their requests. The table
 * `site_requests`, in `constructs/Analytics.ts`, reads them.
 */
const recordFields = [
  "date",
  "time",
  // To leave out HEAD requests, which link checkers send.
  "cs-method",
  "cs-uri-stem",
  "sc-status",
  "sc-bytes",
  "cs(Referer)",
  "cs(User-Agent)",
  "c-country",
  "x-edge-result-type",
];

/**
 * CloudFront's standard logging (v2) of the site's distribution, into the
 * analytics bucket. CloudWatch Logs turns it on only from us-east-1, where the
 * delivery source, destination and delivery must be. Not in the edge stack:
 * that comes before the main stack, and this one needs the main stack's
 * distribution and bucket.
 */
export default class CyranoSiteRequestsStack extends Stack {
  constructor(scope: Construct, id: string, props: Props) {
    super(scope, id, props);
    const deliverySource = new CfnDeliverySource(this, "DeliverySource", {
      name: `cyrano-${stageName}-site`,
      resourceArn: props.siteDistribution.distributionArn,
      logType: "ACCESS_LOGS",
    });
    const deliveryDestination = new CfnDeliveryDestination(
      this,
      "DeliveryDestination",
      {
        name: `cyrano-${stageName}-site-requests`,
        destinationResourceArn: props.siteRequestsDestinationArn,
        // What Athena scans cheaply. It cannot change once the destination
        // exists.
        outputFormat: "parquet",
      },
    );
    const delivery = new CfnDelivery(this, "Delivery", {
      deliverySourceName: deliverySource.name,
      deliveryDestinationArn: deliveryDestination.attrArn,
      recordFields,
      // The days of the table's partitions.
      s3SuffixPath: "{yyyy}/{MM}/{dd}",
    });
    delivery.addResourceDependency(
      deliverySource,
      "The delivery names its source by a plain name, not a reference.",
    );
  }
}
