import { App } from "aws-cdk-lib";
import { Match, Template } from "aws-cdk-lib/assertions";
import { fileURLToPath } from "node:url";
import { expect, it } from "vitest";
import CyranoEdgeStack from "./CyranoEdgeStack.ts";
import CyranoStack from "./CyranoStack.ts";
import type DeploymentConfiguration from "./DeploymentConfiguration.ts";

/**
 * The template of the main stack, built from the placeholders of the site, the
 * relay server and the support app.
 */
function synthesizeCyranoStack(
  deploymentConfiguration: DeploymentConfiguration,
  windowsWaitingListRecipientEmail: string,
): Template {
  const app = new App({ context: { "aws:cdk:bundling-stacks": [] } });
  const env = {
    account: deploymentConfiguration.account,
    region: deploymentConfiguration.region,
  };
  const cyranoEdgeStack = new CyranoEdgeStack(app, "CyranoEdge-production", {
    deploymentConfiguration,
    env: { account: deploymentConfiguration.account, region: "us-east-1" },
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
    windowsWaitingListRecipientEmail,
    env,
    crossRegionReferences: true,
  });
  return Template.fromStack(cyranoStack);
}

/** The trust policy of the role with the given name. */
function findTrustStatements(template: Template, roleName: string): unknown {
  const roles = Object.values(
    template.findResources("AWS::IAM::Role", {
      Properties: { RoleName: roleName },
    }),
  ) as { Properties: { AssumeRolePolicyDocument: { Statement: unknown } } }[];
  return roles[0]?.Properties.AssumeRolePolicyDocument.Statement;
}

interface PolicyStatement {
  Action: string | string[];
  Resource: unknown;
}

/** The statements of the policies attached to the role with the given name. */
function findPolicyStatements(
  template: Template,
  roleName: string,
): PolicyStatement[] {
  const roleIds = Object.keys(
    template.findResources("AWS::IAM::Role", {
      Properties: { RoleName: roleName },
    }),
  );
  const policies = Object.values(
    template.findResources("AWS::IAM::Policy"),
  ) as {
    Properties: {
      Roles: { Ref: string }[];
      PolicyDocument: { Statement: PolicyStatement[] };
    };
  }[];
  return policies
    .filter((policy) =>
      policy.Properties.Roles.some((role) => roleIds.includes(role.Ref)),
    )
    .flatMap((policy) => policy.Properties.PolicyDocument.Statement);
}

it("lets only Amazon issue certificates for the domain", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::Route53::RecordSet", {
    Name: "example.org.",
    Type: "CAA",
    ResourceRecords: ['0 issue "amazon.com"'],
  });
});

it("answers a missing page of the site with its 404 page", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::CloudFront::Distribution", {
    DistributionConfig: Match.objectLike({
      Aliases: ["example.org", "www.example.org"],
      CustomErrorResponses: [
        {
          ErrorCode: 403,
          ResponseCode: 404,
          ResponsePagePath: "/404.html",
          ErrorCachingMinTTL: 300,
        },
        {
          ErrorCode: 404,
          ResponseCode: 404,
          ResponsePagePath: "/404.html",
          ErrorCachingMinTTL: 300,
        },
      ],
    }),
  });
});

it("forbids the site's pages a base element, plugins, posting elsewhere and framing, and restricts nothing else", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::CloudFront::ResponseHeadersPolicy", {
    ResponseHeadersPolicyConfig: Match.objectLike({
      SecurityHeadersConfig: Match.objectLike({
        ContentSecurityPolicy: {
          ContentSecurityPolicy:
            "base-uri 'none'; object-src 'none'; form-action 'self'; frame-ancestors 'none'",
          Override: true,
        },
      }),
    }),
  });
});

it("lets only jobs of the production environment take the deployer role", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  expect(findTrustStatements(template, "cyrano-production-deployer")).toEqual([
    expect.objectContaining({
      Condition: {
        StringEquals: {
          "token.actions.githubusercontent.com:aud": "sts.amazonaws.com",
          "token.actions.githubusercontent.com:sub":
            "repo:owner@1/name@2:environment:production",
        },
      },
    }),
  ]);
});

it("lets only jobs of the release environment take the releaser role", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  expect(findTrustStatements(template, "cyrano-production-releaser")).toEqual([
    expect.objectContaining({
      Condition: {
        StringEquals: {
          "token.actions.githubusercontent.com:aud": "sts.amazonaws.com",
          "token.actions.githubusercontent.com:sub":
            "repo:owner@1/name@2:environment:release",
        },
      },
    }),
  ]);
});

it("lets the releaser role read the manifest of the releases and no other download", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  const readStatements = findPolicyStatements(
    template,
    "cyrano-production-releaser",
  ).filter((statement) => [statement.Action].flat().includes("s3:GetObject*"));
  const downloadsBucketArn = {
    "Fn::GetAtt": [expect.stringMatching(/^SiteDownloadsBucket/), "Arn"],
  };
  expect(readStatements).toEqual([
    expect.objectContaining({
      Resource: [
        downloadsBucketArn,
        { "Fn::Join": ["", [downloadsBucketArn, "/releases.json"]] },
      ],
    }),
  ]);
});

it("deletes the analytics after a year, and Athena's results after a day", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResource("AWS::S3::Bucket", {
    DeletionPolicy: "Retain",
    Properties: {
      BucketName: "cyrano-production-analytics-123456789012",
      LifecycleConfiguration: {
        Rules: [
          { ExpirationInDays: 365, Status: "Enabled" },
          { ExpirationInDays: 1, Prefix: "query-results/", Status: "Enabled" },
        ],
      },
    },
  });
});

it("lets only the account's log deliveries in us-east-1 write the site's requests to the analytics", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::S3::BucketPolicy", {
    Bucket: { Ref: Match.stringLikeRegexp("^AnalyticsBucket") },
    PolicyDocument: {
      Statement: Match.arrayWith([
        {
          Effect: "Allow",
          Principal: { Service: "delivery.logs.amazonaws.com" },
          Action: "s3:PutObject",
          Resource: {
            "Fn::Join": [
              "",
              [
                {
                  "Fn::GetAtt": [
                    Match.stringLikeRegexp("^AnalyticsBucket"),
                    "Arn",
                  ],
                },
                "/site-requests/*",
              ],
            ],
          },
          Condition: {
            StringEquals: {
              "s3:x-amz-acl": "bucket-owner-full-control",
              "aws:SourceAccount": "123456789012",
            },
            ArnLike: {
              "aws:SourceArn":
                "arn:aws:logs:us-east-1:123456789012:delivery-source:*",
            },
          },
        },
      ]),
    },
  });
});

it("serves the relay server on the relay subdomain, with a regional certificate validated through the hosted zone", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::CertificateManager::Certificate", {
    DomainName: "relay.example.org",
    ValidationMethod: "DNS",
    DomainValidationOptions: [
      { DomainName: "relay.example.org", HostedZoneId: "Z0123456789" },
    ],
  });
  template.hasResourceProperties("AWS::ApiGatewayV2::DomainName", {
    DomainName: "relay.example.org",
    DomainNameConfigurations: [Match.objectLike({ EndpointType: "REGIONAL" })],
  });
  template.hasResourceProperties("AWS::Route53::RecordSet", {
    Name: "relay.example.org.",
    Type: "A",
    HostedZoneId: "Z0123456789",
  });
});

it("routes the relay server's connections, disconnections and messages to the relay server's function", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  const routes = Object.values(
    template.findResources("AWS::ApiGatewayV2::Route"),
  ) as { Properties: { RouteKey: string } }[];
  expect(routes.map((route) => route.Properties.RouteKey).toSorted()).toEqual([
    "$connect",
    "$default",
    "$disconnect",
  ]);
  template.resourceCountIs("AWS::ApiGatewayV2::Integration", 1);
});

it("tells the relay server its table and the callback URL of its connections", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::Lambda::Function", {
    Environment: {
      Variables: {
        CYRANO_RELAY_SERVER_TABLE_NAME: Match.anyValue(),
        CYRANO_RELAY_SERVER_CALLBACK_URL: Match.anyValue(),
      },
    },
  });
});

it("gives the relay server's function 10 seconds for each request", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::Lambda::Function", {
    Environment: {
      Variables: Match.objectLike({
        CYRANO_RELAY_SERVER_TABLE_NAME: Match.anyValue(),
      }),
    },
    Timeout: 10,
  });
});

it("destroys the relay server's table with the stack", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResource("AWS::DynamoDB::GlobalTable", {
    DeletionPolicy: "Delete",
    Properties: Match.objectLike({
      TableName: "cyrano-production-relay-server",
    }),
  });
});

it("lets DynamoDB delete the expired items of the relay server's table", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::DynamoDB::GlobalTable", {
    TableName: "cyrano-production-relay-server",
    TimeToLiveSpecification: { AttributeName: "expiresAt", Enabled: true },
  });
});

it("serves the support app on the support subdomain", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::CloudFront::Distribution", {
    DistributionConfig: Match.objectLike({
      Aliases: ["support.example.org"],
      DefaultRootObject: "index.html",
    }),
  });
  template.hasResourceProperties("AWS::Route53::RecordSet", {
    Name: "support.example.org.",
    Type: "A",
    HostedZoneId: "Z0123456789",
  });
  template.hasResourceProperties("AWS::Route53::RecordSet", {
    Name: "support.example.org.",
    Type: "AAAA",
    HostedZoneId: "Z0123456789",
  });
});

it("has browsers ask again for the support app's page on every visit", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("Custom::CDKBucketDeployment", {
    Exclude: ["assets/*"],
    SystemMetadata: { "cache-control": "no-cache" },
  });
});

it("lets browsers keep the support app's hashed assets for a year", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("Custom::CDKBucketDeployment", {
    Exclude: ["*"],
    Include: ["assets/*"],
    SystemMetadata: {
      "cache-control": "public, max-age=31536000, immutable",
    },
  });
});

it("lets the support app connect only to itself and the stage's relay server", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::CloudFront::ResponseHeadersPolicy", {
    ResponseHeadersPolicyConfig: Match.objectLike({
      SecurityHeadersConfig: Match.objectLike({
        ContentSecurityPolicy: {
          ContentSecurityPolicy: Match.stringLikeRegexp(
            "connect-src 'self' wss://relay\\.example\\.org;",
          ),
          Override: true,
        },
      }),
    }),
  });
});

it("lets the support app run only its own scripts and the support protocol's WebAssembly", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::CloudFront::ResponseHeadersPolicy", {
    ResponseHeadersPolicyConfig: Match.objectLike({
      SecurityHeadersConfig: Match.objectLike({
        ContentSecurityPolicy: {
          ContentSecurityPolicy: Match.stringLikeRegexp(
            "^default-src 'none'; script-src 'self' 'wasm-unsafe-eval';",
          ),
          Override: true,
        },
      }),
    }),
  });
});

it("lets the support app start no workers", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::CloudFront::ResponseHeadersPolicy", {
    ResponseHeadersPolicyConfig: Match.objectLike({
      SecurityHeadersConfig: Match.objectLike({
        ContentSecurityPolicy: {
          ContentSecurityPolicy: Match.stringLikeRegexp("; worker-src 'none';"),
          Override: true,
        },
      }),
    }),
  });
});

it("lets the support app use the microphone, and no camera or location", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::CloudFront::ResponseHeadersPolicy", {
    ResponseHeadersPolicyConfig: Match.objectLike({
      CustomHeadersConfig: {
        Items: [
          {
            Header: "Permissions-Policy",
            Value: "microphone=(self), camera=(), geolocation=()",
            Override: true,
          },
        ],
      },
    }),
  });
});

it("emails the Windows waiting list's sign-ups to its configured address", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::SNS::Subscription", {
    Protocol: "email",
    Endpoint: "waiting-list@example.com",
    TopicArn: {
      Ref: Match.stringLikeRegexp("^WindowsWaitingListTopic"),
    },
  });
});

it("sends the Windows waiting list's path, uncached and with every method, to its function", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::CloudFront::Distribution", {
    DistributionConfig: Match.objectLike({
      CacheBehaviors: Match.arrayWith([
        Match.objectLike({
          PathPattern: "/api/windows-waiting-list",
          AllowedMethods: [
            "GET",
            "HEAD",
            "OPTIONS",
            "PUT",
            "PATCH",
            "POST",
            "DELETE",
          ],
          // CloudFront's managed policy CachingDisabled.
          CachePolicyId: "4135ea2d-6df8-44a3-9df3-4b5a84be39ad",
          // CloudFront's managed policy AllViewerExceptHostHeader: the
          // function's URL answers only on its own host.
          OriginRequestPolicyId: "b689b0a8-53d0-40ab-baf2-68738e2966ac",
          FunctionAssociations: Match.absent(),
        }),
      ]),
    }),
  });
  const distributionConfig = (
    Object.values(
      template.findResources("AWS::CloudFront::Distribution"),
    )[0] as {
      Properties: {
        DistributionConfig: {
          CacheBehaviors: { PathPattern: string; TargetOriginId: string }[];
          Origins: { Id: string; DomainName: unknown }[];
        };
      };
    }
  ).Properties.DistributionConfig;
  const targetOriginId = distributionConfig.CacheBehaviors.find(
    (cacheBehavior) =>
      cacheBehavior.PathPattern === "/api/windows-waiting-list",
  )?.TargetOriginId;
  const origin = distributionConfig.Origins.find(
    (distributionOrigin) => distributionOrigin.Id === targetOriginId,
  );
  expect(JSON.stringify(origin?.DomainName)).toMatch(
    /WindowsWaitingListFunctionFunctionUrl/,
  );
});

it("emails the Windows waiting list's digest every morning", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::Events::Rule", {
    ScheduleExpression: "cron(0 7 * * ? *)",
    Targets: [
      Match.objectLike({
        Arn: {
          "Fn::GetAtt": [
            Match.stringLikeRegexp("^WindowsWaitingListDigestFunction"),
            "Arn",
          ],
        },
      }),
    ],
  });
});

it("lets DynamoDB delete the Windows waiting list's sign-ups once they expire", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::DynamoDB::GlobalTable", {
    TableName: "cyrano-production-windows-waiting-list",
    TimeToLiveSpecification: { AttributeName: "expiresAt", Enabled: true },
  });
});

it("emails the alert address when the Windows waiting list's digest function fails", () => {
  // Exercise
  const template = synthesizeCyranoStack(
    {
      account: "123456789012",
      region: "eu-north-1",
      domain: { name: "example.org", hostedZoneId: "Z0123456789" },
      gitHubSubClaimPrefix: "repo:owner@1/name@2",
      alertEmail: "alerts@example.com",
      monthlyBudgetUsd: 120,
    },
    "waiting-list@example.com",
  );

  // Verify
  template.hasResourceProperties("AWS::CloudWatch::Alarm", {
    MetricName: "Errors",
    Dimensions: [
      {
        Name: "FunctionName",
        Value: {
          Ref: Match.stringLikeRegexp("^WindowsWaitingListDigestFunction"),
        },
      },
    ],
    Threshold: 1,
    AlarmActions: [
      { Ref: Match.stringLikeRegexp("^WindowsWaitingListAlarmTopic") },
    ],
  });
  template.hasResourceProperties("AWS::SNS::Subscription", {
    Protocol: "email",
    Endpoint: "alerts@example.com",
    TopicArn: { Ref: Match.stringLikeRegexp("^WindowsWaitingListAlarmTopic") },
  });
});
