/** The answers that carry nothing but their request's ID. */
type BareAnswerType =
  | "roomJoined"
  | "roomFull"
  | "sent"
  | "nameplateJoined"
  | "unknownNameplate"
  | "nameplateSent"
  | "rateLimited"
  | "tooLarge";

/**
 * A message that the relay server may send the support app, which opens no
 * nameplate, as `docs/support-protocol.md` specifies it, once
 * `parseServerMessage` has checked its fields. Byte strings stay in base64url,
 * as they travel.
 */
type ServerMessage =
  | {
      [Type in BareAnswerType]: { type: Type; requestId: number };
    }[BareAnswerType]
  | { type: "nameplateClosed"; requestId: number | null; nameplate: string }
  | {
      type: "error";
      requestId: number | null;
      code: string;
      message: string;
    }
  | { type: "message"; message: string }
  | { type: "nameplatePayload"; nameplate: string; payload: string };

export default ServerMessage;
