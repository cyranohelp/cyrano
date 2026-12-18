/**
 * What the deployment is configured with: under `deployment` in `cdk.json`, but
 * for the values that identify the account or its owner, and the budget, which
 * the deployment passes as context values from repository secrets
 * (`docs/infrastructure.md`).
 */
interface DeploymentConfiguration {
  /** The AWS account the stage is deployed to: `AWS_ACCOUNT_ID`. */
  account: string;
  /** Where the site and the analytics live: a region of the European Union. */
  region: string;
  /**
   * The domain of the site, apex of its Route 53 hosted zone, whose ID is
   * `HOSTED_ZONE_ID`.
   */
  domain: { name: string; hostedZoneId: string };
  /**
   * The start of the subject of the repository's GitHub OIDC tokens, as `gh api
   * repos/<owner>/<name>/actions/oidc/customization/sub` reports it under
   * `sub_claim_prefix`. With immutable subjects it holds the IDs of the owner
   * and the repository, so a renamed or recreated repository of the same name
   * cannot take the roles. `OIDC_SUB_CLAIM_PREFIX`.
   */
  gitHubSubClaimPrefix: string;
  /**
   * Gets the GuardDuty findings, once the subscription of each region is
   * confirmed, and the budget's alert: `ALERT_EMAIL`.
   */
  alertEmail: string;
  /**
   * The monthly cost of the account above which `alertEmail` is alerted:
   * `MONTHLY_BUDGET_USD`.
   */
  monthlyBudgetUsd: number;
}

export default DeploymentConfiguration;
