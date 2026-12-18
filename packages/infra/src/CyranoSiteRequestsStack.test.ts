import { App } from "aws-cdk-lib";
import { Match, Template } from "aws-cdk-lib/assertions";
import { fileURLToPath } from "node:url";
import { expect, it } from "vitest";
import CyranoEdgeStack from "./CyranoEdgeStack.ts";
import CyranoSiteRequestsStack from "./CyranoSiteRequestsStack.ts";
import CyranoStack from "./CyranoStack.ts";
import type DeploymentConfiguration from "./DeploymentConfiguration.ts";

/** The template of the site requests' stack, after the stacks it needs. */
function synthesizeCyranoSiteRequestsStack(
  deploymentConfiguration: DeploymentConfiguration,
): Template {
  const app = new App({ context: { "aws:cdk:bundling-stacks": [] } });
  const edgeEnv = {
    account: deploymentConfiguration.account,
    region: "us-east-1",
  };
  const cyranoEdgeStack = new CyranoEdgeStack(app, "CyranoEdge-production", {
    deploymentConfiguration,
    env: edgeEnv,
    crossRegionReferences: true,
  });
  const cyranoStack = new CyranoStack(app, "Cyrano-production", {
    deploymentConfiguration,
    siteCertificate: cyranoEdgeStack.siteCertificate,
    supportAppCertificate: cyranoEdgeStack.supportAppCertificate,
    gitHubOidcProviderArn:
      "arn:aws:iam::123456789012:oidc-provider/token.actions.githubusercontent.com",
    sitePath: fileURLToPath(new URL("../placeholders/site", import.meta.url)),
    relayServerCodePath: fileURLToPath(
      new URL("../placeholders/relay-server", import.meta.url),
    ),
    supportAppPath: fileURLToPath(
      new URL("../placeholders/support-app", import.meta.url),
    ),
    windowsWaitingListRecipientEmail: "waiting-list@example.com",
    env: {
      account: deploymentConfiguration.account,
      region: deploymentConfiguration.region,
    },
    crossRegionReferences: true,
  });
  const cyranoSiteRequestsStack = new CyranoSiteRequestsStack(
    app,
    "CyranoSiteRequests-production",
    {
      siteDistribution: cyranoStack.siteDistribution,
      siteRequestsDestinationArn: cyranoStack.siteRequestsDestinationArn,
      env: edgeEnv,
      crossRegionReferences: true,
    },
  );
  return Template.fromStack(cyranoSiteRequestsStack);
}

/** The fields of the template's one delivery. */
function findRecordFields(template: Template): unknown {
  const deliveries = Object.values(
    template.findResources("AWS::Logs::Delivery"),
  ) as { Properties: { RecordFields: unknown } }[];
  return deliveries[0]?.Properties.RecordFields;
}

it("logs the requests of the site's distribution to the analytics bucket", () => {
  // Exercise
  const template = synthesizeCyranoSiteRequestsStack({
    account: "123456789012",
    region: "eu-north-1",
    domain: { name: "example.org", hostedZoneId: "Z0123456789" },
    gitHubSubClaimPrefix: "repo:owner@1/name@2",
    alertEmail: "alerts@example.com",
    monthlyBudgetUsd: 120,
  });

  // Verify
  template.hasResourceProperties("AWS::Logs::DeliverySource", {
    Name: "cyrano-production-site",
    LogType: "ACCESS_LOGS",
    ResourceArn: {
      "Fn::Join": [
        "",
        Match.arrayWith([
          ":cloudfront::123456789012:distribution/",
          {
            "Fn::GetAtt": [
              Match.stringLikeRegexp("^ExportsReader"),
              Match.stringLikeRegexp("RefSiteDistribution"),
            ],
          },
        ]),
      ],
    },
  });
  template.hasResourceProperties("AWS::Logs::DeliveryDestination", {
    OutputFormat: "parquet",
    DestinationResourceArn: {
      "Fn::Join": [
        "",
        [
          {
            "Fn::GetAtt": [
              Match.stringLikeRegexp("^ExportsReader"),
              Match.stringLikeRegexp("AnalyticsBucket"),
            ],
          },
          "/site-requests",
        ],
      ],
    },
  });
  template.hasResource("AWS::Logs::Delivery", {
    Properties: {
      DeliverySourceName: "cyrano-production-site",
      S3SuffixPath: "{yyyy}/{MM}/{dd}",
      DeliveryDestinationArn: {
        "Fn::GetAtt": [Match.stringLikeRegexp("^DeliveryDestination"), "Arn"],
      },
    },
    DependsOn: [Match.stringLikeRegexp("^DeliverySource")],
  });
});

it("logs only the fields that count the visits and the downloads", () => {
  // Exercise
  const template = synthesizeCyranoSiteRequestsStack({
    account: "123456789012",
    region: "eu-north-1",
    domain: { name: "example.org", hostedZoneId: "Z0123456789" },
    gitHubSubClaimPrefix: "repo:owner@1/name@2",
    alertEmail: "alerts@example.com",
    monthlyBudgetUsd: 120,
  });

  // Verify
  expect(findRecordFields(template)).toEqual([
    "date",
    "time",
    "cs-method",
    "cs-uri-stem",
    "sc-status",
    "sc-bytes",
    "cs(Referer)",
    "cs(User-Agent)",
    "c-country",
    "x-edge-result-type",
  ]);
});

it("never logs the client's IP address", () => {
  // Exercise
  const template = synthesizeCyranoSiteRequestsStack({
    account: "123456789012",
    region: "eu-north-1",
    domain: { name: "example.org", hostedZoneId: "Z0123456789" },
    gitHubSubClaimPrefix: "repo:owner@1/name@2",
    alertEmail: "alerts@example.com",
    monthlyBudgetUsd: 120,
  });

  // Verify
  const recordFields = findRecordFields(template);
  // Without a list, CloudFront logs its default fields, the address among
  // them.
  expect(recordFields).toEqual(expect.any(Array));
  expect(recordFields).not.toContain("c-ip");
  expect(recordFields).not.toContain("x-forwarded-for");
});
