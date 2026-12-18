import type { App } from "aws-cdk-lib";
import type DeploymentConfiguration from "./DeploymentConfiguration.ts";

type Fields = Record<string, unknown>;

/**
 * The regions of the European Union where the stage may live. The privacy
 * policy promises that Cyrano's servers and storage are in the European Union:
 * London and Zurich are in Europe but not in it.
 */
const europeanUnionRegions = [
  "eu-central-1",
  "eu-north-1",
  "eu-south-1",
  "eu-south-2",
  "eu-west-1",
  "eu-west-3",
];

/**
 * A value that identifies the account or its owner, or tells what the account
 * costs, kept out of `cdk.json`.
 */
interface ContextValue {
  /** The name of the context value that the deployment passes. */
  contextName: string;
  /** The repository secret that the deployment passes it from. */
  secretName: string;
  /** What the value is, for the error. */
  description: string;
  /** The value's format, which a mistyped secret breaks. */
  format: RegExp;
}

function isFields(value: unknown): value is Fields {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function readString(fields: Fields, name: string, path: string): string {
  const value = fields[name];
  if (typeof value !== "string" || value === "") {
    throw new Error(`Set ${path}.${name} in the context of cdk.json.`);
  }
  return value;
}

function readFields(fields: Fields, name: string, path: string): Fields {
  const value = fields[name];
  if (!isFields(value)) {
    throw new Error(`Set ${path}.${name} in the context of cdk.json.`);
  }
  return value;
}

/**
 * Reads a context value that the deployment passes from a repository secret. An
 * unset repository secret arrives as an empty string, which the format refuses:
 * the workflow passes the context value all the same.
 */
function readContextValue(
  app: App,
  { contextName, secretName, description, format }: ContextValue,
): string {
  const value: unknown = app.node.tryGetContext(contextName);
  if (typeof value !== "string" || !format.test(value)) {
    throw new Error(
      `Pass ${description} as the context value ${contextName} (\`--context ${contextName}=<value>\`), as the deployment does from the repository secret ${secretName}.`,
    );
  }
  return value;
}

/**
 * Reads the configuration, failing on any missing or malformed field. What
 * identifies the account or its owner, and the budget, are not in `cdk.json`,
 * which is public: the deployment passes them as context values, from
 * repository secrets. The rest is under `deployment` in `cdk.json`.
 */
export default function readDeploymentConfiguration(
  app: App,
): DeploymentConfiguration {
  const deploymentFields: unknown = app.node.tryGetContext("deployment");
  if (!isFields(deploymentFields)) {
    throw new Error("Set deployment in the context of cdk.json.");
  }
  const domainFields = readFields(deploymentFields, "domain", "deployment");
  const region = readString(deploymentFields, "region", "deployment");
  if (!europeanUnionRegions.includes(region)) {
    throw new Error(
      `Set deployment.region to a region of the European Union (${europeanUnionRegions.join(", ")}), as the privacy policy promises, in the context of cdk.json.`,
    );
  }
  return {
    account: readContextValue(app, {
      contextName: "awsAccountId",
      secretName: "AWS_ACCOUNT_ID",
      description: "the ID of the AWS account, of 12 digits,",
      format: /^\d{12}$/,
    }),
    region,
    domain: {
      name: readString(domainFields, "name", "deployment.domain"),
      hostedZoneId: readContextValue(app, {
        contextName: "hostedZoneId",
        secretName: "HOSTED_ZONE_ID",
        description: "the ID of the domain's Route 53 hosted zone",
        format: /^Z[0-9A-Z]+$/,
      }),
    },
    gitHubSubClaimPrefix: readContextValue(app, {
      contextName: "gitHubSubClaimPrefix",
      // GitHub reserves the names that start with GITHUB_.
      secretName: "OIDC_SUB_CLAIM_PREFIX",
      description:
        "the subject prefix of the repository's GitHub OIDC tokens, starting with repo:,",
      format: /^repo:\S+$/,
    }),
    alertEmail: readContextValue(app, {
      contextName: "alertEmail",
      secretName: "ALERT_EMAIL",
      description: "the address that gets the alerts",
      format: /^[^\s@]+@[^\s@]+$/,
    }),
    monthlyBudgetUsd: Number(
      readContextValue(app, {
        contextName: "monthlyBudgetUsd",
        secretName: "MONTHLY_BUDGET_USD",
        description: "the monthly budget, a whole number of US dollars,",
        format: /^[1-9]\d*$/,
      }),
    ),
  };
}
