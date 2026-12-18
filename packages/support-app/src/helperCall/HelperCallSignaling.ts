import type RoomContent from "../room/RoomContent.ts";

/**
 * How a helper call reaches the user's desktop app: room messages, through the
 * room.
 */
interface HelperCallSignaling {
  /** Resolves once sent; rejects when it cannot be. */
  send: (content: RoomContent) => Promise<void>;
  /** Calls `listener` with each content that the desktop app sends. */
  onContent: (listener: (content: RoomContent) => void) => () => void;
}

export default HelperCallSignaling;
