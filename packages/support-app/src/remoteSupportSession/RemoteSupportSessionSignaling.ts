import type RoomContent from "../room/RoomContent.ts";

/**
 * How a remote support session reaches the user's desktop app: room messages
 * through the relay server, or, in the tests, a desktop app in the same page.
 */
interface RemoteSupportSessionSignaling {
  /** Resolves once sent; rejects when it cannot be. */
  send: (content: RoomContent) => Promise<void>;
  /** Calls `listener` with each content that the desktop app sends. */
  onContent: (listener: (content: RoomContent) => void) => () => void;
}

export default RemoteSupportSessionSignaling;
