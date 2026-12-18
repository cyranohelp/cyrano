import type PointerRect from "./PointerRect.ts";

/** Where a remote support session stands, as its pages show it. */
interface RemoteSupportSessionState {
  /**
   * `connecting` until the media flows; then `connected`. It ends `notStarted`
   * when the `ready` could not be sent, or no offer came within 30 seconds of
   * it, `endedByUser` or `endedByHelper` when that side ended it,
   * `notConnected` when ICE failed before the media flowed, and
   * `connectionLost` when it failed after.
   */
  phase:
    | "connecting"
    | "connected"
    | "notStarted"
    | "endedByUser"
    | "endedByHelper"
    | "notConnected"
    | "connectionLost";
  /** When the media started to flow, in milliseconds since the Unix epoch. */
  connectedAt: number | null;
  /** What the helper last pointed at, or null once they cleared it. */
  pointer: PointerRect | null;
  /**
   * Whether the helper joined with a microphone: without one, it stays off and
   * cannot be turned on.
   */
  hasMicrophone: boolean;
  microphoneOn: boolean;
  /**
   * Whether the user's microphone is on, as the desktop app last said: on until
   * it says, as it does once the `microphone` channel opens.
   */
  userMicrophoneOn: boolean;
}

export default RemoteSupportSessionState;
