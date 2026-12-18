import { CfnOutput, Stack } from "aws-cdk-lib";
import type { StackProps } from "aws-cdk-lib";
import type { ICertificate } from "aws-cdk-lib/aws-certificatemanager";
import type { Distribution } from "aws-cdk-lib/aws-cloudfront";
import { CaaRecord, CaaTag, HostedZone } from "aws-cdk-lib/aws-route53";
import type { Construct } from "constructs";
import Analytics from "./constructs/Analytics.ts";
import ContinuousDelivery from "./constructs/ContinuousDelivery.ts";
import GuardDutyAlerts from "./constructs/GuardDutyAlerts.ts";
import RelayServer from "./constructs/RelayServer.ts";
import Site from "./constructs/Site.ts";
import SupportApp from "./constructs/SupportApp.ts";
import WindowsWaitingList from "./constructs/WindowsWaitingList.ts";
import type DeploymentConfiguration from "./DeploymentConfiguration.ts";

interface Props extends StackProps {
  deploymentConfiguration: DeploymentConfiguration;
  siteCertificate: ICertificate;
  supportAppCertificate: ICertificate;
  /** The identity provider the roles of the workflows trust. */
  gitHubOidcProviderArn: string;
  /** The directory of the site's files. */
  sitePath: string;
  /** The directory with the relay server's `bootstrap` executable. */
  relayServerCodePath: string;
  /** The directory of the support app's files. */
  supportAppPath: string;
  /** Gets the Windows waiting list's sign-ups. */
  windowsWaitingListRecipientEmail: string;
}

/**
 * Everything of the stage that lives in its region. Cyrano's service, as the AI
 * provider, is not deployed until it opens: its server and back office, with
 * their infrastructure and its setup, are not in this repository. The relay
 * server and the support app of remote support are free for everyone, and
 * deployed.
 */
export default class CyranoStack extends Stack {
  /** For the stack of the site's requests, in us-east-1. */
  siteDistribution: Distribution;
  siteRequestsDestinationArn: string;

  constructor(scope: Construct, id: string, props: Props) {
    super(scope, id, props);
    const { deploymentConfiguration } = props;
    const { domain } = deploymentConfiguration;
    const hostedZone = HostedZone.fromHostedZoneAttributes(this, "HostedZone", {
      hostedZoneId: domain.hostedZoneId,
      zoneName: domain.name,
    });
    // Only Amazon may issue certificates for the domain and its subdomains.
    new CaaRecord(this, "CaaRecord", {
      zone: hostedZone,
      values: [{ flag: 0, tag: CaaTag.ISSUE, value: "amazon.com" }],
    });
    new GuardDutyAlerts(this, "GuardDutyAlerts", {
      alertEmail: deploymentConfiguration.alertEmail,
    });

    const windowsWaitingList = new WindowsWaitingList(
      this,
      "WindowsWaitingList",
      {
        recipientEmail: props.windowsWaitingListRecipientEmail,
        alertEmail: deploymentConfiguration.alertEmail,
      },
    );
    const site = new Site(this, "Site", {
      domainName: domain.name,
      hostedZone,
      certificate: props.siteCertificate,
      sitePath: props.sitePath,
      windowsWaitingListSignUpFunctionUrl: windowsWaitingList.signUpFunctionUrl,
    });
    const analytics = new Analytics(this, "Analytics");
    const relayServer = new RelayServer(this, "RelayServer", {
      domainName: domain.name,
      hostedZone,
      relayServerCodePath: props.relayServerCodePath,
    });
    new SupportApp(this, "SupportApp", {
      domainName: domain.name,
      hostedZone,
      certificate: props.supportAppCertificate,
      relayUrl: relayServer.url,
      supportAppPath: props.supportAppPath,
    });
    this.siteDistribution = site.distribution;
    this.siteRequestsDestinationArn = analytics.siteRequestsDestinationArn;
    const continuousDelivery = new ContinuousDelivery(
      this,
      "ContinuousDelivery",
      {
        gitHubOidcProviderArn: props.gitHubOidcProviderArn,
        gitHubSubClaimPrefix: deploymentConfiguration.gitHubSubClaimPrefix,
        site,
      },
    );

    // The workflows' repository variables and secrets come from these.
    const outputs: Record<string, string> = {
      DeployerRoleArn: continuousDelivery.deployerRole.roleArn,
      DownloadsBucketName: site.downloadsBucket.bucketName,
      SiteDistributionId: site.distribution.distributionId,
      ReleaserRoleArn: continuousDelivery.releaserRole.roleArn,
      AnalyticsBucketName: analytics.bucket.bucketName,
      AnalyticsDatabaseName: analytics.databaseName,
      AnalyticsWorkGroupName: analytics.workGroupName,
    };
    for (const [name, value] of Object.entries(outputs)) {
      new CfnOutput(this, name, { value });
    }
    // The desktop app's default configuration names it.
    new CfnOutput(this, "RelayUrl", { value: relayServer.url });
  }
}
