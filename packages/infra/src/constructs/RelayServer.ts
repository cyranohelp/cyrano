import { Duration, RemovalPolicy } from "aws-cdk-lib";
import {
  DomainName,
  WebSocketApi,
  WebSocketStage,
} from "aws-cdk-lib/aws-apigatewayv2";
import { WebSocketLambdaIntegration } from "aws-cdk-lib/aws-apigatewayv2-integrations";
import {
  Certificate,
  CertificateValidation,
} from "aws-cdk-lib/aws-certificatemanager";
import { AttributeType, TableV2 } from "aws-cdk-lib/aws-dynamodb";
import {
  Architecture,
  Code,
  Function as LambdaFunction,
  Runtime,
} from "aws-cdk-lib/aws-lambda";
import { LogGroup, RetentionDays } from "aws-cdk-lib/aws-logs";
import { ARecord, RecordTarget } from "aws-cdk-lib/aws-route53";
import type { IHostedZone } from "aws-cdk-lib/aws-route53";
import { ApiGatewayv2DomainProperties } from "aws-cdk-lib/aws-route53-targets";
import { Construct } from "constructs";
import stageName from "../stageName.ts";

interface Props {
  /** The apex domain: the server answers on `relay.` of it. */
  domainName: string;
  hostedZone: IHostedZone;
  /** The directory with the server's `bootstrap` executable. */
  relayServerCodePath: string;
}

/**
 * The relay server of the support protocol: API Gateway's WebSocket API, on its
 * own domain, routes every connection, disconnection and message to one Lambda
 * function, which keeps the server's state in one DynamoDB table and delivers
 * through the API's Management API. Free for everyone: any client may connect,
 * with no authentication, and joins the room of a join token.
 */
export default class RelayServer extends Construct {
  /** Where the desktop app and the support app connect. */
  url: string;

  constructor(scope: Construct, id: string, props: Props) {
    super(scope, id);
    const domainName = `relay.${props.domainName}`;
    this.url = `wss://${domainName}`;

    // Connections, rooms, counts and nameplates, which all expire within
    // hours: nothing in it outlasts a remote support session.
    const table = new TableV2(this, "Table", {
      tableName: `cyrano-${stageName}-relay-server`,
      partitionKey: { name: "pk", type: AttributeType.STRING },
      sortKey: { name: "sk", type: AttributeType.STRING },
      timeToLiveAttribute: "expiresAt",
      removalPolicy: RemovalPolicy.DESTROY,
    });

    const logGroup = new LogGroup(this, "LogGroup", {
      retention: RetentionDays.ONE_MONTH,
      removalPolicy: RemovalPolicy.DESTROY,
    });
    const relayServerFunction = new LambdaFunction(this, "Function", {
      runtime: Runtime.PROVIDED_AL2023,
      architecture: Architecture.ARM_64,
      handler: "bootstrap",
      code: Code.fromAsset(props.relayServerCodePath),
      memorySize: 256,
      // Lambda's default of 3 seconds could cut a cold start followed by a
      // request's few DynamoDB calls, or a disconnection's few dozen, which
      // closes up to 17 nameplates one after another; API Gateway waits 29
      // seconds at most.
      timeout: Duration.seconds(10),
      logGroup,
      environment: {
        CYRANO_RELAY_SERVER_TABLE_NAME: table.tableName,
      },
    });
    table.grantReadWriteData(relayServerFunction);

    const integration = new WebSocketLambdaIntegration(
      "Integration",
      relayServerFunction,
    );
    const webSocketApi = new WebSocketApi(this, "Api", {
      apiName: `cyrano-${stageName}-relay-server`,
      connectRouteOptions: { integration },
      disconnectRouteOptions: { integration },
      defaultRouteOptions: { integration },
    });

    const certificate = new Certificate(this, "Certificate", {
      domainName,
      validation: CertificateValidation.fromDns(props.hostedZone),
    });
    const apiDomainName = new DomainName(this, "DomainName", {
      domainName,
      certificate,
    });
    const stage = new WebSocketStage(this, "Stage", {
      webSocketApi,
      stageName,
      autoDeploy: true,
      domainMapping: { domainName: apiDomainName },
      // Each connection may make 1200 requests an hour, and each room pass
      // 2400 room messages, which the server counts; this bounds what everyone
      // together costs.
      throttle: { rateLimit: 50, burstLimit: 100 },
    });
    stage.grantManagementApiAccess(relayServerFunction);
    relayServerFunction.addEnvironment(
      "CYRANO_RELAY_SERVER_CALLBACK_URL",
      stage.callbackUrl,
    );

    new ARecord(this, "AliasRecord", {
      zone: props.hostedZone,
      recordName: domainName,
      target: RecordTarget.fromAlias(
        new ApiGatewayv2DomainProperties(
          apiDomainName.regionalDomainName,
          apiDomainName.regionalHostedZoneId,
        ),
      ),
    });
  }
}
