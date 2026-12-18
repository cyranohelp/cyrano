import { Match, Rule } from "aws-cdk-lib/aws-events";
import { SnsTopic } from "aws-cdk-lib/aws-events-targets";
import { CfnDetector } from "aws-cdk-lib/aws-guardduty";
import { Topic } from "aws-cdk-lib/aws-sns";
import { EmailSubscription } from "aws-cdk-lib/aws-sns-subscriptions";
import { Construct } from "constructs";

interface Props {
  alertEmail: string;
}

/**
 * GuardDuty in the stack's region, which emails its findings of medium severity
 * and above: nobody reads them in the console.
 */
export default class GuardDutyAlerts extends Construct {
  constructor(scope: Construct, id: string, props: Props) {
    super(scope, id);
    new CfnDetector(this, "Detector", { enable: true });
    const topic = new Topic(this, "Topic", {
      displayName: "Cyrano security findings",
    });
    topic.addSubscription(new EmailSubscription(props.alertEmail));
    new Rule(this, "FindingsRule", {
      eventPattern: {
        source: ["aws.guardduty"],
        detailType: ["GuardDuty Finding"],
        detail: { severity: Match.greaterThanOrEqual(4) },
      },
      targets: [new SnsTopic(topic)],
    });
  }
}
