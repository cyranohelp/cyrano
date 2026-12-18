import { Stack } from "aws-cdk-lib";
import {
  PolicyStatement,
  Role,
  WebIdentityPrincipal,
} from "aws-cdk-lib/aws-iam";
import { Construct } from "constructs";
import stageName from "../stageName.ts";
import type Site from "./Site.ts";

interface Props {
  gitHubOidcProviderArn: string;
  /** See `DeploymentConfiguration.gitHubSubClaimPrefix`. */
  gitHubSubClaimPrefix: string;
  /** Where releases publish the installers. */
  site: Site;
}

/** Lets the jobs of one of the repository's GitHub environments take a role. */
function createGitHubPrincipal(
  props: Props,
  environmentName: string,
): WebIdentityPrincipal {
  return new WebIdentityPrincipal(props.gitHubOidcProviderArn, {
    StringEquals: {
      "token.actions.githubusercontent.com:aud": "sts.amazonaws.com",
      "token.actions.githubusercontent.com:sub": `${props.gitHubSubClaimPrefix}:environment:${environmentName}`,
    },
  });
}

/**
 * The roles the workflows take, without any stored credentials: one deploys
 * this infrastructure, the other publishes a release's installers.
 */
export default class ContinuousDelivery extends Construct {
  deployerRole: Role;
  releaserRole: Role;

  constructor(scope: Construct, id: string, props: Props) {
    super(scope, id);
    // The jobs of the GitHub environment named after the stage, `production`,
    // which only the `main` branch and the tags `v*` may deploy to.
    this.deployerRole = new Role(this, "DeployerRole", {
      roleName: `cyrano-${stageName}-deployer`,
      assumedBy: createGitHubPrincipal(props, stageName),
    });
    // CDK deploys through the roles its bootstrap created, in every region.
    this.deployerRole.addToPolicy(
      new PolicyStatement({
        actions: ["sts:AssumeRole"],
        resources: [
          Stack.of(this).formatArn({
            service: "iam",
            region: "",
            resource: "role",
            resourceName: "cdk-*",
          }),
        ],
      }),
    );

    // The jobs of the GitHub environment `release`, which only the tags `v*`
    // may deploy to, and which holds the signing secrets.
    this.releaserRole = new Role(this, "ReleaserRole", {
      roleName: `cyrano-${stageName}-releaser`,
      assumedBy: createGitHubPrincipal(props, "release"),
    });
    props.site.downloadsBucket.grantPut(this.releaserRole);
    // A release adds itself to the manifest of the releases, so it reads it
    // first. It reads nothing else.
    props.site.downloadsBucket.grantRead(this.releaserRole, "releases.json");
    props.site.distribution.grantCreateInvalidation(this.releaserRole);
  }
}
