import { Stack } from "aws-cdk-lib";
import type { StackProps } from "aws-cdk-lib";
import { OidcProviderNative } from "aws-cdk-lib/aws-iam";
import type { Construct } from "constructs";

/**
 * What the account holds once: the GitHub identity provider, which the roles of
 * the workflows trust. An account can have only one, so it lives apart from the
 * stage's stacks.
 */
export default class CyranoContinuousDeliveryStack extends Stack {
  gitHubOidcProviderArn: string;

  constructor(scope: Construct, id: string, props: StackProps) {
    super(scope, id, props);
    this.gitHubOidcProviderArn = new OidcProviderNative(this, "GitHub", {
      url: "https://token.actions.githubusercontent.com",
      clientIds: ["sts.amazonaws.com"],
    }).oidcProviderArn;
  }
}
