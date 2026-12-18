import type ServerMessage from "./ServerMessage.ts";

/**
 * What the relay server sends unasked: a room message, a nameplate's payload,
 * or the other side's closing of a nameplate.
 */
type PassedMessage =
  | Extract<ServerMessage, { type: "message" | "nameplatePayload" }>
  | { type: "nameplateClosed"; requestId: null; nameplate: string };

export default PassedMessage;
