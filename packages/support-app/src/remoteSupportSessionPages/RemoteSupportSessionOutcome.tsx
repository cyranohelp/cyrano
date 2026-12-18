import type { ComponentProps } from "react";
import type HelperCallState from "../helperCall/HelperCallState.ts";
import type RemoteSupportSessionState from "../remoteSupportSession/RemoteSupportSessionState.ts";
import type RemoteSupportSessionTexts from "../texts/RemoteSupportSessionTexts.ts";
import useTexts from "../texts/useTexts.ts";
import Icon from "../ui/Icon.tsx";
import StatusDisc from "../ui/StatusDisc.tsx";

/**
 * The phases in which a remote support session has ended, or a helper call has
 * ended without one: the helper who hung up goes straight back to the room.
 */
type EndPhase =
  | Exclude<RemoteSupportSessionState["phase"], "connecting" | "connected">
  | Exclude<
      HelperCallState["phase"],
      "reaching" | "ringing" | "answered" | "hungUp"
    >;

interface Props {
  phase: EndPhase;
  name: string;
  onBack: () => void;
}

interface Outcome {
  /**
   * The same as the desktop app's for the same outcome: neutral for an end,
   * attention for a wait that ended, failed for a connection that did not
   * work.
   */
  discColour: ComponentProps<typeof StatusDisc>["colour"];
  icon: ComponentProps<typeof Icon>["name"];
  title: string;
  text: string;
}

/**
 * How a remote support session ended, or a helper call that none answered,
 * under a large status disc, and the way back to the room.
 */
export default function RemoteSupportSessionOutcome({
  phase,
  name,
  onBack,
}: Props) {
  const { common, remoteSupportSession: texts } = useTexts();
  const { discColour, icon, title, text } = outcomeOf(phase, name, texts);
  return (
    <div className="page page-centred">
      <StatusDisc colour={discColour} size="large">
        <Icon name={icon} size={56} strokeWidth={2.4} />
      </StatusDisc>
      <div className="heading">
        <h1 className="title">{title}</h1>
        <p className="lead">{text}</p>
      </div>
      <button type="button" className="button button-primary" onClick={onBack}>
        {common.back}
      </button>
    </div>
  );
}

function outcomeOf(
  phase: EndPhase,
  name: string,
  texts: RemoteSupportSessionTexts,
): Outcome {
  switch (phase) {
    case "notStarted":
      return {
        discColour: "red",
        icon: "cross",
        title: texts.notStartedTitle,
        text: texts.notStartedText(name),
      };
    case "notConnected":
      return {
        discColour: "red",
        icon: "cross",
        title: texts.notConnectedTitle,
        text: texts.notConnectedText(name),
      };
    case "connectionLost":
      return {
        discColour: "red",
        icon: "cross",
        title: texts.connectionLostTitle,
        text: texts.connectionLostText(name),
      };
    case "endedByUser":
      return {
        discColour: "raised",
        icon: "handsetDown",
        title: texts.endedTitle,
        text: texts.endedByUser(name),
      };
    case "endedByHelper":
      return {
        discColour: "raised",
        icon: "handsetDown",
        title: texts.endedTitle,
        text: texts.endedByYou,
      };
    // A helper call that no remote support session answered: declined is an
    // end, the others a wait that ended.
    case "declined":
      return {
        discColour: "raised",
        icon: "handsetDown",
        title: texts.helperCallDeclinedTitle(name),
        text: texts.helperCallDeclinedText(name),
      };
    case "notAnswered":
      return {
        discColour: "yellow",
        icon: "exclamation",
        title: texts.helperCallNotAnsweredTitle(name),
        text: texts.helperCallNotAnsweredText(name),
      };
    case "unreachable":
      return {
        discColour: "yellow",
        icon: "exclamation",
        title: texts.helperCallUnreachableTitle(name),
        text: texts.helperCallUnreachableText,
      };
    case "busy":
      return {
        discColour: "yellow",
        icon: "exclamation",
        title: texts.helperCallBusyTitle(name),
        text: texts.helperCallBusyText,
      };
  }
}
