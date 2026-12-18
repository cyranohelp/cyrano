import { App } from "aws-cdk-lib";
import CyranoContinuousDeliveryStack from "./CyranoContinuousDeliveryStack.ts";
import CyranoEdgeStack from "./CyranoEdgeStack.ts";
import CyranoSiteRequestsStack from "./CyranoSiteRequestsStack.ts";
import CyranoStack from "./CyranoStack.ts";
import readDeploymentConfiguration from "./readDeploymentConfiguration.ts";
import readSourcePaths from "./readSourcePaths.ts";
import readWindowsWaitingListRecipientEmail from "./readWindowsWaitingListRecipientEmail.ts";
import stageName from "./stageName.ts";

const app = new App();
const deploymentConfiguration = readDeploymentConfiguration(app);
const { account, region } = deploymentConfiguration;
const { sitePath, relayServerCodePath, supportAppPath } = readSourcePaths(app);

const cyranoContinuousDeliveryStack = new CyranoContinuousDeliveryStack(
  app,
  "CyranoContinuousDelivery",
  { env: { account, region } },
);
const cyranoEdgeStack = new CyranoEdgeStack(app, `CyranoEdge-${stageName}`, {
  deploymentConfiguration,
  env: { account, region: "us-east-1" },
  crossRegionReferences: true,
});
const cyranoStack = new CyranoStack(app, `Cyrano-${stageName}`, {
  deploymentConfiguration,
  siteCertificate: cyranoEdgeStack.siteCertificate,
  supportAppCertificate: cyranoEdgeStack.supportAppCertificate,
  gitHubOidcProviderArn: cyranoContinuousDeliveryStack.gitHubOidcProviderArn,
  sitePath,
  relayServerCodePath,
  supportAppPath,
  windowsWaitingListRecipientEmail: readWindowsWaitingListRecipientEmail(app),
  env: { account, region },
  crossRegionReferences: true,
});
new CyranoSiteRequestsStack(app, `CyranoSiteRequests-${stageName}`, {
  siteDistribution: cyranoStack.siteDistribution,
  siteRequestsDestinationArn: cyranoStack.siteRequestsDestinationArn,
  env: { account, region: "us-east-1" },
  crossRegionReferences: true,
});
