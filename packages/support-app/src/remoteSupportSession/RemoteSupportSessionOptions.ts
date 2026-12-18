import type RemoteSupportSessionSignaling from "./RemoteSupportSessionSignaling.ts";

/** What a remote support session starts from. */
interface RemoteSupportSessionOptions {
  remoteSupportSessionId: string;
  signaling: RemoteSupportSessionSignaling;
  /**
   * The helper's microphone, which the remote support session stops when it
   * ends; null when the helper called without one: then it sends no audio, and
   * tells the desktop app that their microphone is off.
   */
  microphone: MediaStream | null;
  /** The protocol's STUN servers unless given others, as tests give none. */
  iceServers?: RTCIceServer[];
}

export default RemoteSupportSessionOptions;
