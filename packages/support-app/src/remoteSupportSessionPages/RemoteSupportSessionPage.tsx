import { useState } from "react";
import type { MouseEvent } from "react";
import type RemoteSupportSession from "../remoteSupportSession/RemoteSupportSession.ts";
import type RemoteSupportSessionState from "../remoteSupportSession/RemoteSupportSessionState.ts";
import type UserProfile from "../room/UserProfile.ts";
import useTexts from "../texts/useTexts.ts";
import Icon from "../ui/Icon.tsx";
import Portrait from "../ui/Portrait.tsx";
import FloatingToolbar from "./FloatingToolbar.tsx";
import RemoteSupportSessionTools from "./RemoteSupportSessionTools.tsx";
import ScreenView from "./ScreenView.tsx";
import toolbarPlacement from "./toolbarPlacement.ts";
import useElementSize from "./useElementSize.ts";
import useMediaQuery from "./useMediaQuery.ts";
import useRemoteSupportSessionDuration from "./useRemoteSupportSessionDuration.ts";
import VoiceMeter from "./VoiceMeter.tsx";

interface Props {
  remoteSupportSession: RemoteSupportSession;
  remoteSupportSessionState: RemoteSupportSessionState;
  /** The user's name and photo. */
  userProfile: UserProfile;
}

interface Size {
  width: number;
  height: number;
}

/**
 * The screens that show the bar layout: those whose main pointer is a finger,
 * phones and tablets, and windows too narrow for the floating toolbar.
 */
const BAR_LAYOUT_QUERY = "(pointer: coarse), (max-width: 600px)";

/** The screens whose main pointer is a finger, which the touch hint suits. */
const COARSE_MAIN_POINTER_QUERY = "(pointer: coarse)";

/**
 * A remote support session in progress: on a computer, the whole screen with a
 * small toolbar that the helper can move, beside, under or over it; on a phone,
 * a tablet or in a narrow window, the bar layout, the screen between the user's
 * name and a bar of tools. In either layout, a mouse and a finger each point
 * their own way, as `ScreenView` tells them apart.
 */
export default function RemoteSupportSessionPage({
  remoteSupportSession,
  remoteSupportSessionState,
  userProfile,
}: Props) {
  const { remoteSupportSession: texts } = useTexts();
  const { name, photoUrl } = userProfile;
  const duration = useRemoteSupportSessionDuration(
    remoteSupportSessionState.connectedAt,
  );
  const barLayout = useMediaQuery(BAR_LAYOUT_QUERY);
  const coarseMainPointer = useMediaQuery(COARSE_MAIN_POINTER_QUERY);
  const [pageElement, setPageElement] = useState<HTMLElement | null>(null);
  const pageSize = useElementSize(pageElement);
  const [videoSize, setVideoSize] = useState<Size | null>(null);
  const placement =
    videoSize === null || pageSize.width === 0
      ? null
      : toolbarPlacement(pageSize, videoSize);
  const connecting = remoteSupportSessionState.phase === "connecting";
  const screen = (
    <>
      <h1 className="visually-hidden">{texts.screenOf(name)}</h1>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint={
          coarseMainPointer
            ? texts.pointHintTouch(name)
            : texts.pointHintMouse(name)
        }
        hintTooltip={!coarseMainPointer}
        onVideoSize={setVideoSize}
      />
      {connecting && (
        <div className="stage-notice" role="status">
          <span className="spinner spinner-large" aria-hidden="true" />
          <span>{texts.connecting(name)}</span>
        </div>
      )}
    </>
  );
  // Beside the user's name, as the desktop app shows the helper's: their
  // voice while their microphone is on, and their muted microphone in its
  // place.
  const userVoice = remoteSupportSessionState.userMicrophoneOn ? (
    <VoiceMeter
      stream={remoteSupportSession.remoteStream}
      speakingLabel={texts.speaking(name)}
    />
  ) : (
    <span
      className="user-microphone-off"
      role="img"
      aria-label={texts.userMicrophoneOff(name)}
    >
      <Icon name="microphoneOff" size={24} />
    </span>
  );
  // A finger's long press draws on the screen, in either layout: the
  // browser's menu must not open over it, nor anywhere around it.
  const preventContextMenu = (event: MouseEvent<HTMLElement>) =>
    event.preventDefault();

  if (barLayout) {
    return (
      <div
        className="remote-support-session remote-support-session-bar"
        onContextMenu={preventContextMenu}
      >
        <div className="remote-support-session-top">
          <Portrait name={name} photoUrl={photoUrl} size={32} />
          <div className="remote-support-session-top-text">
            <div className="remote-support-session-name">{name}</div>
            <div className="remote-support-session-status">
              {duration === "" ? "" : texts.inRemoteSupportSession(duration)}
            </div>
            {/* In the status's place where the stylesheet makes the bars a
                rail, too narrow for the status. */}
            <div className="remote-support-session-duration">{duration}</div>
          </div>
          {userVoice}
        </div>
        <div className="stage-frame">{screen}</div>
        <RemoteSupportSessionTools
          remoteSupportSession={remoteSupportSession}
          remoteSupportSessionState={remoteSupportSessionState}
          layout="bar"
        />
      </div>
    );
  }
  return (
    <div
      ref={setPageElement}
      className="remote-support-session"
      onContextMenu={preventContextMenu}
    >
      <div
        className="stage-frame"
        style={{
          marginRight: placement?.reservedRight ?? 0,
          marginBottom: placement?.reservedBottom ?? 0,
        }}
      >
        {screen}
      </div>
      {placement !== null && (
        <FloatingToolbar
          // A new orientation starts again from the toolbar's new place.
          key={placement.orientation}
          label={texts.remoteSupportSessionWith(name)}
          moveLabel={texts.moveTools}
          orientation={placement.orientation}
          centre={placement.centre}
        >
          <div className="toolbar-user">
            <Portrait name={name} photoUrl={photoUrl} size={32} />
            <div className="toolbar-user-text">
              <div className="toolbar-name">{name}</div>
              <div className="toolbar-time">{duration}</div>
            </div>
            {userVoice}
          </div>
          <div className="toolbar-rule" aria-hidden="true" />
          <RemoteSupportSessionTools
            remoteSupportSession={remoteSupportSession}
            remoteSupportSessionState={remoteSupportSessionState}
            layout="toolbar"
          />
        </FloatingToolbar>
      )}
    </div>
  );
}
