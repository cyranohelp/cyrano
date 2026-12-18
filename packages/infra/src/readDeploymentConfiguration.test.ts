import { App } from "aws-cdk-lib";
import { expect, it } from "vitest";
import readDeploymentConfiguration from "./readDeploymentConfiguration.ts";

it("reads the monthly budget from its context value as a number", () => {
  // Exercise
  const app = new App({
    context: {
      deployment: {
        region: "eu-north-1",
        domain: { name: "example.org" },
      },
      awsAccountId: "123456789012",
      hostedZoneId: "Z0123456789",
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: "120",
    },
  });
  const deploymentConfiguration = readDeploymentConfiguration(app);

  // Verify
  expect(deploymentConfiguration.monthlyBudgetUsd).toBe(120);
});

it("reads the values of the repository secrets from their context values", () => {
  // Exercise
  const app = new App({
    context: {
      deployment: {
        region: "eu-north-1",
        domain: { name: "example.org" },
      },
      awsAccountId: "123456789012",
      hostedZoneId: "Z0123456789",
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: "120",
    },
  });
  const deploymentConfiguration = readDeploymentConfiguration(app);

  // Verify
  expect(deploymentConfiguration).toMatchObject({
    account: "123456789012",
    domain: { name: "example.org", hostedZoneId: "Z0123456789" },
    gitHubSubClaimPrefix: "repo:owner@1/name@2",
    alertEmail: "alerts@example.com",
  });
});

it("refuses a region in Europe outside the European Union", () => {
  // Exercise
  const app = new App({
    context: {
      deployment: {
        region: "eu-west-2",
        domain: { name: "example.org" },
      },
      awsAccountId: "123456789012",
      hostedZoneId: "Z0123456789",
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: "120",
    },
  });
  const readConfiguration = () => readDeploymentConfiguration(app);

  // Verify
  expect(readConfiguration).toThrow(
    /deployment\.region to a region of the European Union/,
  );
});

it.each([
  ["awsAccountId", "AWS_ACCOUNT_ID"],
  ["hostedZoneId", "HOSTED_ZONE_ID"],
  ["gitHubSubClaimPrefix", "OIDC_SUB_CLAIM_PREFIX"],
  ["alertEmail", "ALERT_EMAIL"],
  ["monthlyBudgetUsd", "MONTHLY_BUDGET_USD"],
])(
  "refuses a missing context value %s, naming its repository secret %s",
  (contextName: string, secretName: string) => {
    // Exercise
    const context: Record<string, unknown> = {
      deployment: {
        region: "eu-north-1",
        domain: { name: "example.org" },
      },
      awsAccountId: "123456789012",
      hostedZoneId: "Z0123456789",
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: "120",
    };
    delete context[contextName];
    const app = new App({ context });
    const readConfiguration = () => readDeploymentConfiguration(app);

    // Verify
    expect(readConfiguration).toThrow(secretName);
  },
);

it.each([
  ["awsAccountId", "", "empty, as an unset secret is"],
  ["awsAccountId", "12345678901", "one digit short"],
  ["hostedZoneId", "", "empty, as an unset secret is"],
  ["hostedZoneId", "zone 0123", "not a Route 53 ID"],
  ["gitHubSubClaimPrefix", "", "empty, as an unset secret is"],
  ["gitHubSubClaimPrefix", "owner/name", "without repo:"],
  ["alertEmail", "", "empty, as an unset secret is"],
  ["alertEmail", "alerts.example.com", "without @"],
  ["monthlyBudgetUsd", "", "empty, as an unset secret is"],
  ["monthlyBudgetUsd", "0", "zero"],
  ["monthlyBudgetUsd", "120.5", "not a whole number"],
])(
  "refuses a context value %s of %j, %s",
  (contextName: string, value: string, _description: string) => {
    // Exercise
    const app = new App({
      context: {
        deployment: {
          region: "eu-north-1",
          domain: { name: "example.org" },
        },
        awsAccountId: "123456789012",
        hostedZoneId: "Z0123456789",
        gitHubSubClaimPrefix: "repo:owner@1/name@2",
        alertEmail: "alerts@example.com",
        monthlyBudgetUsd: "120",
        [contextName]: value,
      },
    });
    const readConfiguration = () => readDeploymentConfiguration(app);

    // Verify
    expect(readConfiguration).toThrow(`context value ${contextName}`);
  },
);
