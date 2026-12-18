import { App } from "aws-cdk-lib";
import { Match, Template } from "aws-cdk-lib/assertions";
import { it } from "vitest";
import CyranoEdgeStack from "./CyranoEdgeStack.ts";

it("emails when the costs of the month exceed the budget", () => {
  // Setup SUT
  const app = new App();

  // Exercise
  const cyranoEdgeStack = new CyranoEdgeStack(app, "CyranoEdge-production", {
    deploymentConfiguration: {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    env: { account: "123456789012", region: "us-east-1" },
  });

  // Verify
  Template.fromStack(cyranoEdgeStack).hasResourceProperties(
    "AWS::Budgets::Budget",
    {
      Budget: {
        BudgetType: "COST",
        TimeUnit: "MONTHLY",
        BudgetLimit: { Amount: 120, Unit: "USD" },
      },
      NotificationsWithSubscribers: [
        {
          Notification: {
            NotificationType: "ACTUAL",
            ComparisonOperator: "GREATER_THAN",
            Threshold: 100,
            ThresholdType: "PERCENTAGE",
          },
          Subscribers: [
            { SubscriptionType: "EMAIL", Address: "alerts@example.com" },
          ],
        },
      ],
    },
  );
});

it("turns on GuardDuty in us-east-1 and emails its findings of medium severity and above", () => {
  // Setup SUT
  const app = new App();

  // Exercise
  const cyranoEdgeStack = new CyranoEdgeStack(app, "CyranoEdge-production", {
    deploymentConfiguration: {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    env: { account: "123456789012", region: "us-east-1" },
  });

  // Verify
  const template = Template.fromStack(cyranoEdgeStack);
  template.hasResourceProperties("AWS::GuardDuty::Detector", { Enable: true });
  template.hasResourceProperties("AWS::SNS::Subscription", {
    Protocol: "email",
    Endpoint: "alerts@example.com",
  });
  template.hasResourceProperties("AWS::Events::Rule", {
    EventPattern: {
      source: ["aws.guardduty"],
      "detail-type": ["GuardDuty Finding"],
      detail: { severity: [{ numeric: [">=", 4] }] },
    },
    Targets: [
      Match.objectLike({ Arn: { Ref: Match.stringLikeRegexp("Topic") } }),
    ],
  });
});

it("certifies the site on the apex and www", () => {
  // Setup SUT
  const app = new App();

  // Exercise
  const cyranoEdgeStack = new CyranoEdgeStack(app, "CyranoEdge-production", {
    deploymentConfiguration: {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    env: { account: "123456789012", region: "us-east-1" },
  });

  // Verify
  const template = Template.fromStack(cyranoEdgeStack);
  template.hasResourceProperties("AWS::CertificateManager::Certificate", {
    DomainName: "example.org",
    SubjectAlternativeNames: ["www.example.org"],
  });
});

it("certifies the support app on support with a certificate of its own", () => {
  // Setup SUT
  const app = new App();

  // Exercise
  const cyranoEdgeStack = new CyranoEdgeStack(app, "CyranoEdge-production", {
    deploymentConfiguration: {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    env: { account: "123456789012", region: "us-east-1" },
  });

  // Verify
  const template = Template.fromStack(cyranoEdgeStack);
  template.hasResourceProperties("AWS::CertificateManager::Certificate", {
    DomainName: "support.example.org",
    SubjectAlternativeNames: Match.absent(),
  });
});
