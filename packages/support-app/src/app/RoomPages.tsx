import { useEffect, useState, useSyncExternalStore } from "react";
import type { ReactNode } from "react";
import HelperCall from "../helperCall/HelperCall.ts";
import RemoteSupportSession from "../remoteSupportSession/RemoteSupportSession.ts";
import RemoteSupportSessionOutcome from "../remoteSupportSessionPages/RemoteSupportSessionOutcome.tsx";
import RemoteSupportSessionPage from "../remoteSupportSessionPages/RemoteSupportSessionPage.tsx";
import type Room from "../room/Room.ts";
import type RoomState from "../room/RoomState.ts";
import type UserProfile from "../room/UserProfile.ts";
import CallingPage from "../roomPages/CallingPage.tsx";
import RoomPage from "../roomPages/RoomPage.tsx";

interface Props {
  room: Room;
  roomState: RoomState;
  /**
   * The user's name and photo, or the name that the support key was saved under
   * and the photo saved beside it until they come.
   */
  userProfile: UserProfile;
  /** Asks the browser for the helper's microphone. */
  openMicrophone: () => Promise<MediaStream>;
  /**
   * Wraps a page in the app's header and column; a remote support session fills
   * the window.
   */
  inPage: (content: ReactNode) => ReactNode;
  onHelpAnother: () => void;
}

const NO_SUBSCRIPTION = () => () => undefined;

/**
 * The unlocked support app: the room, the helper call that the helper makes
 * from it, then the remote support session that answers it, from its screen to
 * its end.
 */
export default function RoomPages({
  room,
  roomState,
  userProfile,
  openMicrophone,
  inPage,
  onHelpAnother,
}: Props) {
  const [remoteSupportSession, setRemoteSupportSession] =
    useState<RemoteSupportSession | null>(null);
  const remoteSupportSessionState = useSyncExternalStore(
    remoteSupportSession?.subscribe ?? NO_SUBSCRIPTION,
    () => remoteSupportSession?.state ?? null,
  );
  const [helperCall, setHelperCall] = useState<HelperCall | null>(null);
  const helperCallState = useSyncExternalStore(
    helperCall?.subscribe ?? NO_SUBSCRIPTION,
    () => helperCall?.state ?? null,
  );

  // The waits between attempts to reach the relay server grow to 30 seconds:
  // the network's return, or the helper's return to the app, cuts them short.
  useEffect(() => {
    const connectNow = () => {
      if (document.visibilityState === "visible") {
        room.connectNow();
      }
    };
    window.addEventListener("online", connectNow);
    document.addEventListener("visibilitychange", connectNow);
    return () => {
      window.removeEventListener("online", connectNow);
      document.removeEventListener("visibilitychange", connectNow);
    };
  }, [room]);

  // A helper who closes the tab ends the remote support session, which would
  // otherwise keep the user's microphone and screen on until the desktop app
  // finds the connection lost.
  useEffect(() => {
    if (remoteSupportSession === null) {
      return;
    }
    const endRemoteSupportSession = () => {
      const { phase } = remoteSupportSession.state;
      if (phase === "connecting" || phase === "connected") {
        remoteSupportSession.end();
      }
    };
    window.addEventListener("pagehide", endRemoteSupportSession);
    return () =>
      window.removeEventListener("pagehide", endRemoteSupportSession);
  }, [remoteSupportSession]);

  // A helper who closes the tab hangs up, or the user's desktop app would ring
  // for a helper call that nobody waits for.
  useEffect(() => {
    if (helperCall === null) {
      return;
    }
    const hangUp = () => helperCall.hangUp();
    window.addEventListener("pagehide", hangUp);
    return () => window.removeEventListener("pagehide", hangUp);
  }, [helperCall]);

  const startRemoteSupportSession = (
    remoteSupportSessionId: string,
    microphone: MediaStream | null,
  ) => {
    const newRemoteSupportSession = new RemoteSupportSession({
      remoteSupportSessionId,
      signaling: room,
      microphone,
    });
    setRemoteSupportSession(newRemoteSupportSession);
    newRemoteSupportSession.start().catch((error: unknown) => {
      console.warn("The remote support session did not start.", error);
    });
  };

  const startHelperCall = (microphone: MediaStream | null) => {
    const newHelperCall = new HelperCall({
      signaling: room,
      microphone,
      // The remote support session that answers the helper call takes its
      // place.
      onAnswer: (remoteSupportSessionId, answeredMicrophone) => {
        setHelperCall(null);
        startRemoteSupportSession(remoteSupportSessionId, answeredMicrophone);
      },
    });
    setHelperCall(newHelperCall);
    void newHelperCall.start();
  };

  if (remoteSupportSession !== null && remoteSupportSessionState !== null) {
    if (
      remoteSupportSessionState.phase === "connecting" ||
      remoteSupportSessionState.phase === "connected"
    ) {
      return (
        <RemoteSupportSessionPage
          remoteSupportSession={remoteSupportSession}
          remoteSupportSessionState={remoteSupportSessionState}
          userProfile={userProfile}
        />
      );
    }
    return inPage(
      <RemoteSupportSessionOutcome
        phase={remoteSupportSessionState.phase}
        name={userProfile.name}
        onBack={() => setRemoteSupportSession(null)}
      />,
    );
  }
  if (helperCall !== null && helperCallState !== null) {
    switch (helperCallState.phase) {
      case "reaching":
      case "ringing":
        return inPage(
          <CallingPage
            userProfile={userProfile}
            ringing={helperCallState.phase === "ringing"}
            onHangUp={() => {
              helperCall.hangUp();
              setHelperCall(null);
            }}
          />,
        );
      case "declined":
      case "notAnswered":
      case "unreachable":
      case "busy":
        return inPage(
          <RemoteSupportSessionOutcome
            phase={helperCallState.phase}
            name={userProfile.name}
            onBack={() => setHelperCall(null)}
          />,
        );
      // Back in the room: the helper hung up, or the remote support session
      // that answered the helper call shows.
      case "answered":
      case "hungUp":
        break;
    }
  }
  return inPage(
    <RoomPage
      userProfile={userProfile}
      roomState={roomState}
      openMicrophone={openMicrophone}
      onCall={startHelperCall}
      onHelpAnother={onHelpAnother}
    />,
  );
}
