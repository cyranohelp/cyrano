import { useEffect, useRef } from "react";
import type RemoteSupportSession from "../remoteSupportSession/RemoteSupportSession.ts";
import type RemoteSupportSessionState from "../remoteSupportSession/RemoteSupportSessionState.ts";
import useTexts from "../texts/useTexts.ts";
import Icon from "../ui/Icon.tsx";

interface Props {
  remoteSupportSession: RemoteSupportSession;
  remoteSupportSessionState: RemoteSupportSessionState;
  /** The floating toolbar, or the bar layout's bar of tools. */
  layout: "toolbar" | "bar";
}

/**
 * Clearing the pointer, the microphone and ending the remote support session,
 * and the user's voice, which plays while they show.
 */
export default function RemoteSupportSessionTools({
  remoteSupportSession,
  remoteSupportSessionState,
  layout,
}: Props) {
  const { remoteSupportSession: texts } = useTexts();
  const voice = useRef<HTMLAudioElement>(null);

  useEffect(() => {
    if (voice.current !== null) {
      voice.current.srcObject = remoteSupportSession.remoteStream;
    }
  }, [remoteSupportSession]);

  const { hasMicrophone, microphoneOn, pointer } = remoteSupportSessionState;
  const microphoneTitle = !hasMicrophone
    ? texts.noMicrophone
    : microphoneOn
      ? texts.turnOffMicrophone
      : texts.turnOnMicrophone;
  return (
    <>
      <audio ref={voice} autoPlay />
      <div
        className={
          layout === "toolbar" ? "tools" : "remote-support-session-bottom"
        }
        role="toolbar"
        aria-label={texts.tools}
      >
        <button
          type="button"
          className="tool"
          disabled={pointer === null}
          aria-label={texts.clearPointer}
          title={texts.clearPointer}
          onClick={() => remoteSupportSession.pointAt(null)}
        >
          <Icon name="clearPointer" size={24} />
        </button>
        <button
          type="button"
          className="tool"
          disabled={!hasMicrophone}
          aria-pressed={microphoneOn}
          aria-label={texts.microphone}
          title={microphoneTitle}
          onClick={() => remoteSupportSession.setMicrophoneOn(!microphoneOn)}
        >
          <Icon
            name={microphoneOn ? "microphone" : "microphoneOff"}
            size={24}
          />
        </button>
        <button
          type="button"
          className="tool tool-end"
          aria-label={texts.end}
          title={texts.end}
          onClick={() => remoteSupportSession.end()}
        >
          <Icon name="handsetDown" size={24} />
        </button>
      </div>
    </>
  );
}
