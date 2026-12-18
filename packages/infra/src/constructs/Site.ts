import { Duration, RemovalPolicy } from "aws-cdk-lib";
import type { ICertificate } from "aws-cdk-lib/aws-certificatemanager";
import {
  AllowedMethods,
  CachePolicy,
  Distribution,
  FunctionCode,
  FunctionEventType,
  FunctionRuntime,
  Function as CloudFrontFunction,
  HeadersFrameOption,
  HeadersReferrerPolicy,
  OriginRequestPolicy,
  ResponseHeadersPolicy,
  ViewerProtocolPolicy,
} from "aws-cdk-lib/aws-cloudfront";
import type { BehaviorOptions } from "aws-cdk-lib/aws-cloudfront";
import {
  FunctionUrlOrigin,
  S3BucketOrigin,
} from "aws-cdk-lib/aws-cloudfront-origins";
import type { IFunctionUrl } from "aws-cdk-lib/aws-lambda";
import { AaaaRecord, ARecord, RecordTarget } from "aws-cdk-lib/aws-route53";
import type { IHostedZone } from "aws-cdk-lib/aws-route53";
import { CloudFrontTarget } from "aws-cdk-lib/aws-route53-targets";
import { BlockPublicAccess, Bucket } from "aws-cdk-lib/aws-s3";
import { BucketDeployment, Source } from "aws-cdk-lib/aws-s3-deployment";
import { Construct } from "constructs";
import { fileURLToPath } from "node:url";
import getBucketName from "./getBucketName.ts";

interface Props {
  /** The apex domain; `www.` redirects to it. */
  domainName: string;
  hostedZone: IHostedZone;
  certificate: ICertificate;
  /** The directory of the site's build, deployed as it is. */
  sitePath: string;
  /** Where the Windows waiting list's form posts its sign-ups. */
  windowsWaitingListSignUpFunctionUrl: IFunctionUrl;
}

/**
 * The public site: its pages, replaced on every deployment, under `/downloads/`
 * the desktop app's installers, which the workflow of a release tag uploads,
 * and at `/api/windows-waiting-list` the sign-up function of the Windows
 * waiting list, on the pages' own origin.
 */
export default class Site extends Construct {
  distribution: Distribution;
  downloadsBucket: Bucket;

  constructor(scope: Construct, id: string, props: Props) {
    super(scope, id);
    // Built files, which can always be deployed again.
    const pagesBucket = new Bucket(this, "PagesBucket", {
      bucketName: getBucketName(this, "site"),
      blockPublicAccess: BlockPublicAccess.BLOCK_ALL,
      enforceSSL: true,
      removalPolicy: RemovalPolicy.DESTROY,
      autoDeleteObjects: true,
    });
    // Apart from the pages, so that their deployments never prune it.
    this.downloadsBucket = new Bucket(this, "DownloadsBucket", {
      bucketName: getBucketName(this, "downloads"),
      blockPublicAccess: BlockPublicAccess.BLOCK_ALL,
      enforceSSL: true,
      removalPolicy: RemovalPolicy.RETAIN,
    });

    const siteRequestFunction = new CloudFrontFunction(this, "SiteRequest", {
      runtime: FunctionRuntime.JS_2_0,
      code: FunctionCode.fromFile({
        filePath: fileURLToPath(
          new URL("../../functions/siteRequest.js", import.meta.url),
        ),
      }),
    });
    // CloudFront's managed security headers, and a content security policy
    // that restricts only what the pages never use: a `<base>` element,
    // plugins, a form that posts elsewhere than the site's own origin, where
    // the Windows waiting list's sign-ups go, and framing. It restricts no
    // script and no style, so it has no `default-src` either: the pages run
    // inline scripts that must run before their first paint, and have many
    // `style` attributes.
    const responseHeadersPolicy = new ResponseHeadersPolicy(
      this,
      "ResponseHeaders",
      {
        securityHeadersBehavior: {
          contentSecurityPolicy: {
            contentSecurityPolicy:
              "base-uri 'none'; object-src 'none'; form-action 'self'; frame-ancestors 'none'",
            override: true,
          },
          contentTypeOptions: { override: true },
          frameOptions: {
            frameOption: HeadersFrameOption.DENY,
            override: true,
          },
          referrerPolicy: {
            referrerPolicy:
              HeadersReferrerPolicy.STRICT_ORIGIN_WHEN_CROSS_ORIGIN,
            override: true,
          },
          strictTransportSecurity: {
            accessControlMaxAge: Duration.days(365),
            includeSubdomains: false,
            override: true,
          },
        },
      },
    );
    const sharedBehavior: Omit<BehaviorOptions, "origin"> = {
      viewerProtocolPolicy: ViewerProtocolPolicy.REDIRECT_TO_HTTPS,
      responseHeadersPolicy,
      functionAssociations: [
        {
          function: siteRequestFunction,
          eventType: FunctionEventType.VIEWER_REQUEST,
        },
      ],
    };
    // A release replaces the installers under the same names; the release
    // workflow invalidates them too, but a cached copy is never stale long.
    const downloadsCachePolicy = new CachePolicy(this, "DownloadsCache", {
      defaultTtl: Duration.minutes(5),
      maxTtl: Duration.minutes(5),
      minTtl: Duration.seconds(0),
    });
    this.distribution = new Distribution(this, "Distribution", {
      domainNames: [props.domainName, `www.${props.domainName}`],
      certificate: props.certificate,
      defaultRootObject: "index.html",
      defaultBehavior: {
        origin: S3BucketOrigin.withOriginAccessControl(pagesBucket),
        ...sharedBehavior,
      },
      additionalBehaviors: {
        "/downloads/*": {
          origin: S3BucketOrigin.withOriginAccessControl(this.downloadsBucket),
          cachePolicy: downloadsCachePolicy,
          ...sharedBehavior,
        },
        // Every request reaches the function: none is cached, and none goes
        // through the pages' function, which would rewrite its path. The
        // function's URL needs its own host, not the site's.
        "/api/windows-waiting-list": {
          origin: new FunctionUrlOrigin(
            props.windowsWaitingListSignUpFunctionUrl,
          ),
          viewerProtocolPolicy: ViewerProtocolPolicy.REDIRECT_TO_HTTPS,
          responseHeadersPolicy,
          allowedMethods: AllowedMethods.ALLOW_ALL,
          cachePolicy: CachePolicy.CACHING_DISABLED,
          originRequestPolicy:
            OriginRequestPolicy.ALL_VIEWER_EXCEPT_HOST_HEADER,
        },
      },
      // A missing page or download gets the site's 404 page. S3 answers a
      // missing key with 403, since CloudFront may not list the buckets.
      errorResponses: [403, 404].map((httpStatus) => ({
        httpStatus,
        responseHttpStatus: 404,
        responsePagePath: "/404.html",
        ttl: Duration.minutes(5),
      })),
    });

    new BucketDeployment(this, "PagesDeployment", {
      sources: [Source.asset(props.sitePath)],
      destinationBucket: pagesBucket,
      distribution: this.distribution,
      distributionPaths: ["/*"],
      memoryLimit: 512,
    });

    const target = RecordTarget.fromAlias(
      new CloudFrontTarget(this.distribution),
    );
    const createAliasRecords = (idPrefix: string, recordName: string) => {
      new AaaaRecord(this, `${idPrefix}AaaaRecord`, {
        zone: props.hostedZone,
        recordName,
        target,
      });
      new ARecord(this, `${idPrefix}ARecord`, {
        zone: props.hostedZone,
        recordName,
        target,
      });
    };
    createAliasRecords("Apex", props.domainName);
    createAliasRecords("Www", `www.${props.domainName}`);
  }
}
