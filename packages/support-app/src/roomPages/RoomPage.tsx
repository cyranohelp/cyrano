import { useState } from "react";
import type RoomState from "../room/RoomState.ts";
import type UserProfile from "../room/UserProfile.ts";
import useTexts from "../texts/useTexts.ts";
import FramedMessage from "../ui/FramedMessage.tsx";
import Icon from "../ui/Icon.tsx";
import Portrait from "../ui/Portrait.tsx";

interface Props {
  /** The user's name and photo. */
  userProfile: UserProfile;
  roomState: RoomState;
  /** Asks the browser for the helper's microphone. */
  openMicrophone: () => Promise<MediaStream>;
  /** Calls the user with the helper's microphone, or without one. */
  onCall: (microphone: MediaStream | null) => void;
  onHelpAnother: () => void;
}

/**
 * The room, while the helper waits there to call the user, as the user asked
 * for help on the phone. Calling asks for the microphone first, which the click
 * allows the browser to do, so that the remote support session that answers the
 * helper call starts at once. A helper whose device has no microphone that
 * works calls without one at once; a helper who refused it is asked to allow
 * it, and may call again, or call without it, as the user who answers can still
 * be heard.
 */
export default function RoomPage({
  userProfile,
  roomState,
  openMicrophone,
  onCall,
  onHelpAnother,
}: Props) {
  const { room } = useTexts();
  const { name, photoUrl } = userProfile;
  const [calling, setCalling] = useState(false);
  const [microphoneDenied, setMicrophoneDenied] = useState(false);

  const call = () => {
    setCalling(true);
    setMicrophoneDenied(false);
    openMicrophone().then(onCall, (error: unknown) => {
      console.warn("No microphone.", error);
      // Only a refusal can be undone, in the site's settings. Any other
      // failure, such as no microphone (NotFoundError), one that another
      // app holds (NotReadableError) or none that meets the constraints
      // (OverconstrainedError), leaves no microphone to use.
      if (error instanceof DOMException && error.name === "NotAllowedError") {
        setCalling(false);
        setMicrophoneDenied(true);
      } else {
        onCall(null);
      }
    });
  };

  const callWithoutMicrophone = () => {
    setCalling(true);
    onCall(null);
  };

  const connected = roomState.connectionState === "connected";
  return (
    <div className="page page-centred">
      <div className="room-pulse">
        <span className="room-pulse-ring" aria-hidden="true" />
        <Portrait name={name} photoUrl={photoUrl} size={96} />
      </div>
      <div className="heading">
        <h1 className="title">{room.waitingTitle(name)}</h1>
        <p className="lead">{room.waitingText(name)}</p>
      </div>
      <div
        className={connected ? "presence presence-connected" : "presence"}
        role="status"
      >
        <span className="presence-dot-box" aria-hidden="true">
          <span className="presence-dot" />
        </span>
        <span>{connected ? room.connected : room.connecting}</span>
      </div>
      {microphoneDenied && (
        <FramedMessage tone="error" text={room.microphoneDenied} />
      )}
      <div className="buttons buttons-centred">
        <button
          type="button"
          className="button button-primary"
          // Calling sends `call` at once, which needs the connection.
          disabled={calling || !connected}
          onClick={call}
        >
          <Icon name="handset" size={20} strokeWidth={2.6} />
          {room.call(name)}
        </button>
        {microphoneDenied && (
          <button
            type="button"
            className="button button-secondary"
            disabled={calling || !connected}
            onClick={callWithoutMicrophone}
          >
            {room.callWithoutMicrophone}
          </button>
        )}
        <button
          type="button"
          className="button button-secondary"
          onClick={onHelpAnother}
        >
          {room.helpAnother}
        </button>
      </div>
    </div>
  );
}
