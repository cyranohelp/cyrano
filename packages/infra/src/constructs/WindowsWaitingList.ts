import { Duration, RemovalPolicy } from "aws-cdk-lib";
import {
  Alarm,
  ComparisonOperator,
  TreatMissingData,
} from "aws-cdk-lib/aws-cloudwatch";
import { SnsAction } from "aws-cdk-lib/aws-cloudwatch-actions";
import { AttributeType, TableV2 } from "aws-cdk-lib/aws-dynamodb";
import { Rule, Schedule } from "aws-cdk-lib/aws-events";
import { LambdaFunction as LambdaFunctionTarget } from "aws-cdk-lib/aws-events-targets";
import { PolicyStatement } from "aws-cdk-lib/aws-iam";
import {
  Architecture,
  Code,
  FunctionUrlAuthType,
  Function as LambdaFunction,
  Runtime,
} from "aws-cdk-lib/aws-lambda";
import type { FunctionUrl } from "aws-cdk-lib/aws-lambda";
import { LogGroup, RetentionDays } from "aws-cdk-lib/aws-logs";
import { Topic } from "aws-cdk-lib/aws-sns";
import { EmailSubscription } from "aws-cdk-lib/aws-sns-subscriptions";
import { Construct } from "constructs";
import { fileURLToPath } from "node:url";
import stageName from "../stageName.ts";

interface Props {
  /** Gets the daily digest, once the topic's subscription is confirmed. */
  recipientEmail: string;
  /**
   * Gets the functions' alarms, once their topic's subscription is confirmed:
   * otherwise a digest that stops would look like a day without sign-ups.
   */
  alertEmail: string;
}

/**
 * The site's Windows waiting list: a sign-up function, which the site's
 * distribution serves at `/api/windows-waiting-list`, saves each address that a
 * visitor leaves there in a table, and a digest function emails them all, once
 * a day, through an SNS topic, then deletes them from the table, so that the
 * recipient writes to them once, when Cyrano runs on Windows. However many
 * sign-ups a day brings, one email reports them. An alarm emails the alert
 * address whenever either function fails, the digest included when sign-ups
 * wait and nobody has confirmed the topic's subscription.
 */
export default class WindowsWaitingList extends Construct {
  /** The sign-up function's own URL, the origin of the site's behavior. */
  signUpFunctionUrl: FunctionUrl;

  constructor(scope: Construct, id: string, props: Props) {
    super(scope, id);
    // The sign-ups since the last digest, by address, so that one address
    // signed up twice is one sign-up. Each expires a month after it was
    // saved, in case no digest takes it.
    const table = new TableV2(this, "Table", {
      tableName: `cyrano-${stageName}-windows-waiting-list`,
      partitionKey: { name: "email", type: AttributeType.STRING },
      timeToLiveAttribute: "expiresAt",
      removalPolicy: RemovalPolicy.DESTROY,
    });
    const topic = new Topic(this, "Topic", {
      displayName: "Cyrano Windows waiting list",
    });
    topic.addSubscription(new EmailSubscription(props.recipientEmail));

    const code = Code.fromAsset(
      fileURLToPath(
        new URL("../../functions/windowsWaitingList", import.meta.url),
      ),
    );
    const environment = {
      WINDOWS_WAITING_LIST_TABLE_NAME: table.tableName,
      WINDOWS_WAITING_LIST_TOPIC_ARN: topic.topicArn,
    };
    // The functions log no address, only their failures.
    const createFunction = (functionId: string, handler: string) =>
      new LambdaFunction(this, functionId, {
        runtime: Runtime.NODEJS_26_X,
        architecture: Architecture.ARM_64,
        handler,
        code,
        memorySize: 256,
        timeout: Duration.seconds(30),
        logGroup: new LogGroup(this, `${functionId}LogGroup`, {
          retention: RetentionDays.ONE_MONTH,
          removalPolicy: RemovalPolicy.DESTROY,
        }),
        environment,
      });

    const signUpFunction = createFunction("Function", "index.handler");
    table.grantWriteData(signUpFunction);
    // Public, as the form is: the site's distribution is its only caller
    // that matters, and the function checks every request itself.
    this.signUpFunctionUrl = signUpFunction.addFunctionUrl({
      authType: FunctionUrlAuthType.NONE,
    });

    const digestFunction = createFunction("DigestFunction", "digest.handler");
    table.grantReadWriteData(digestFunction);
    topic.grantPublish(digestFunction);
    // To keep the sign-ups while the subscription is not confirmed.
    digestFunction.addToRolePolicy(
      new PolicyStatement({
        actions: ["sns:GetTopicAttributes"],
        resources: [topic.topicArn],
      }),
    );
    // Every morning in the European Union.
    new Rule(this, "DigestSchedule", {
      schedule: Schedule.cron({ minute: "0", hour: "7" }),
      targets: [new LambdaFunctionTarget(digestFunction)],
    });

    // An hour with a failure raises the alarm, and the next hour without one
    // clears it: a digest that keeps failing alerts again every morning.
    const alarmTopic = new Topic(this, "AlarmTopic", {
      displayName: "Cyrano Windows waiting list alarms",
    });
    alarmTopic.addSubscription(new EmailSubscription(props.alertEmail));
    const alarmedFunctions = [
      {
        alarmId: "SignUpErrorsAlarm",
        name: "sign-up",
        alarmedFunction: signUpFunction,
      },
      {
        alarmId: "DigestErrorsAlarm",
        name: "digest",
        alarmedFunction: digestFunction,
      },
    ];
    for (const { alarmId, name, alarmedFunction } of alarmedFunctions) {
      new Alarm(this, alarmId, {
        alarmDescription: `The Windows waiting list's ${name} function failed: read its log group.`,
        metric: alarmedFunction.metricErrors({ period: Duration.hours(1) }),
        threshold: 1,
        evaluationPeriods: 1,
        comparisonOperator:
          ComparisonOperator.GREATER_THAN_OR_EQUAL_TO_THRESHOLD,
        treatMissingData: TreatMissingData.NOT_BREACHING,
      }).addAlarmAction(new SnsAction(alarmTopic));
    }
  }
}
