import { Stack } from "aws-cdk-lib";
import type { StackProps } from "aws-cdk-lib";
import { CfnBudget } from "aws-cdk-lib/aws-budgets";
import {
  Certificate,
  CertificateValidation,
} from "aws-cdk-lib/aws-certificatemanager";
import type { ICertificate } from "aws-cdk-lib/aws-certificatemanager";
import { HostedZone } from "aws-cdk-lib/aws-route53";
import type { Construct } from "constructs";
import GuardDutyAlerts from "./constructs/GuardDutyAlerts.ts";
import type DeploymentConfiguration from "./DeploymentConfiguration.ts";
import stageName from "./stageName.ts";

interface Props extends StackProps {
  deploymentConfiguration: DeploymentConfiguration;
}

/**
 * What CloudFront only accepts from us-east-1: the certificates of the site and
 * of the support app. And GuardDuty, for the region, and the budget.
 */
export default class CyranoEdgeStack extends Stack {
  /** For the site, on the apex and `www`. */
  siteCertificate: ICertificate;
  /**
   * For the support app, on `support`. A certificate of its own: adding
   * `support` to the site's would replace that one, whose new ARN the
   * cross-region export refuses to change while the site's distribution uses
   * it.
   */
  supportAppCertificate: ICertificate;

  constructor(scope: Construct, id: string, props: Props) {
    super(scope, id, props);
    const { deploymentConfiguration } = props;
    new GuardDutyAlerts(this, "GuardDutyAlerts", {
      alertEmail: deploymentConfiguration.alertEmail,
    });
    // For the whole account, which runs nothing but Cyrano: more means
    // something runs that should not. Here because CloudFormation has no
    // budgets in every region.
    new CfnBudget(this, "MonthlyCostBudget", {
      budget: {
        budgetName: `cyrano-${stageName}-monthly-cost`,
        budgetType: "COST",
        timeUnit: "MONTHLY",
        budgetLimit: {
          amount: deploymentConfiguration.monthlyBudgetUsd,
          unit: "USD",
        },
      },
      notificationsWithSubscribers: [
        {
          notification: {
            notificationType: "ACTUAL",
            comparisonOperator: "GREATER_THAN",
            threshold: 100,
            thresholdType: "PERCENTAGE",
          },
          subscribers: [
            {
              subscriptionType: "EMAIL",
              address: deploymentConfiguration.alertEmail,
            },
          ],
        },
      ],
    });

    const { domain } = deploymentConfiguration;
    const validation = CertificateValidation.fromDns(
      HostedZone.fromHostedZoneAttributes(this, "HostedZone", {
        hostedZoneId: domain.hostedZoneId,
        zoneName: domain.name,
      }),
    );
    this.siteCertificate = new Certificate(this, "SiteCertificate", {
      domainName: domain.name,
      subjectAlternativeNames: [`www.${domain.name}`],
      validation,
    });
    this.supportAppCertificate = new Certificate(
      this,
      "SupportAppCertificate",
      { domainName: `support.${domain.name}`, validation },
    );
  }
}
