import { Duration, RemovalPolicy } from "aws-cdk-lib";
import type { ICertificate } from "aws-cdk-lib/aws-certificatemanager";
import {
  Distribution,
  HeadersFrameOption,
  HeadersReferrerPolicy,
  ResponseHeadersPolicy,
  ViewerProtocolPolicy,
} from "aws-cdk-lib/aws-cloudfront";
import { S3BucketOrigin } from "aws-cdk-lib/aws-cloudfront-origins";
import { AaaaRecord, ARecord, RecordTarget } from "aws-cdk-lib/aws-route53";
import type { IHostedZone } from "aws-cdk-lib/aws-route53";
import { CloudFrontTarget } from "aws-cdk-lib/aws-route53-targets";
import { BlockPublicAccess, Bucket } from "aws-cdk-lib/aws-s3";
import {
  BucketDeployment,
  CacheControl,
  Source,
} from "aws-cdk-lib/aws-s3-deployment";
import { Construct } from "constructs";
import getBucketName from "./getBucketName.ts";

interface Props {
  /** The apex domain: the app answers on `support.` of it. */
  domainName: string;
  hostedZone: IHostedZone;
  /** The edge certificate of `support.` of the domain. */
  certificate: ICertificate;
  /** The relay server's WebSocket URL, the only server the app reaches. */
  relayUrl: string;
  /** The directory of the support app's build, deployed as it is. */
  supportAppPath: string;
}

/**
 * The support app of remote support: its static files, replaced on every
 * deployment, behind CloudFront on its own subdomain. It holds the helper's
 * support keys, so it gets a strict content security policy: its own scripts
 * and the support protocol's WebAssembly, no workers, and the relay server as
 * its only connection.
 */
export default class SupportApp extends Construct {
  distribution: Distribution;

  constructor(scope: Construct, id: string, props: Props) {
    super(scope, id);
    const domainName = `support.${props.domainName}`;
    // Built files, which can always be deployed again.
    const filesBucket = new Bucket(this, "FilesBucket", {
      bucketName: getBucketName(this, "support-app"),
      blockPublicAccess: BlockPublicAccess.BLOCK_ALL,
      enforceSSL: true,
      removalPolicy: RemovalPolicy.DESTROY,
      autoDeleteObjects: true,
    });

    const contentSecurityPolicy = [
      "default-src 'none'",
      "script-src 'self' 'wasm-unsafe-eval'",
      // Without it, workers would fall back to `script-src`.
      "worker-src 'none'",
      "style-src 'self'",
      // The user's photo, which each `open` carries, shows as an object URL.
      "img-src 'self' blob:",
      "font-src 'self'",
      `connect-src 'self' ${props.relayUrl}`,
      "media-src 'self' blob: mediastream:",
      "manifest-src 'self'",
      "base-uri 'none'",
      "form-action 'none'",
      "frame-ancestors 'none'",
    ].join("; ");
    const responseHeadersPolicy = new ResponseHeadersPolicy(
      this,
      "ResponseHeaders",
      {
        securityHeadersBehavior: {
          contentSecurityPolicy: { contentSecurityPolicy, override: true },
          contentTypeOptions: { override: true },
          frameOptions: {
            frameOption: HeadersFrameOption.DENY,
            override: true,
          },
          referrerPolicy: {
            referrerPolicy: HeadersReferrerPolicy.NO_REFERRER,
            override: true,
          },
          strictTransportSecurity: {
            accessControlMaxAge: Duration.days(365),
            includeSubdomains: false,
            override: true,
          },
        },
        customHeadersBehavior: {
          customHeaders: [
            {
              // The microphone of remote support sessions, and nothing else.
              header: "Permissions-Policy",
              value: "microphone=(self), camera=(), geolocation=()",
              override: true,
            },
          ],
        },
      },
    );
    this.distribution = new Distribution(this, "Distribution", {
      domainNames: [domainName],
      certificate: props.certificate,
      defaultRootObject: "index.html",
      defaultBehavior: {
        origin: S3BucketOrigin.withOriginAccessControl(filesBucket),
        viewerProtocolPolicy: ViewerProtocolPolicy.REDIRECT_TO_HTTPS,
        responseHeadersPolicy,
      },
      // The app is one page, which keeps its pages in its state: any other
      // path is missing. S3 answers a missing key with 403, since CloudFront may not
      // list the bucket.
      errorResponses: [403, 404].map((httpStatus) => ({
        httpStatus,
        responseHttpStatus: 404,
        responsePagePath: "/index.html",
        ttl: Duration.minutes(5),
      })),
    });

    // Vite names every file under `assets/` after its content, so a browser
    // may keep them for good. It asks for the other files again on every
    // visit: a page kept from an earlier deployment would name assets that
    // this one prunes. Each deployment prunes only its own files.
    const hashedAssetsDeployment = new BucketDeployment(
      this,
      "HashedAssetsDeployment",
      {
        sources: [Source.asset(props.supportAppPath)],
        destinationBucket: filesBucket,
        exclude: ["*"],
        include: ["assets/*"],
        cacheControl: [
          CacheControl.setPublic(),
          CacheControl.maxAge(Duration.days(365)),
          CacheControl.immutable(),
        ],
        memoryLimit: 512,
      },
    );
    const filesDeployment = new BucketDeployment(this, "FilesDeployment", {
      sources: [Source.asset(props.supportAppPath)],
      destinationBucket: filesBucket,
      exclude: ["assets/*"],
      cacheControl: [CacheControl.noCache()],
      distribution: this.distribution,
      distributionPaths: ["/*"],
      memoryLimit: 512,
    });
    // The new page names the new assets: they must be there first.
    filesDeployment.node.addDependency(hashedAssetsDeployment);

    const target = RecordTarget.fromAlias(
      new CloudFrontTarget(this.distribution),
    );
    new AaaaRecord(this, "AaaaRecord", {
      zone: props.hostedZone,
      recordName: domainName,
      target,
    });
    new ARecord(this, "ARecord", {
      zone: props.hostedZone,
      recordName: domainName,
      target,
    });
  }
}
