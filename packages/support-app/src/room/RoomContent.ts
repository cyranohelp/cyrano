/**
 * The content of a room message, as `docs/support-protocol.md` specifies it.
 * The bindings check the JSON of what they open, so an opened content is one of
 * these.
 */
type RoomContent =
  | {
      type: "open";
      remoteSupportSessionId: string;
      /**
       * The helper call that the user answered with this remote support
       * session, whose device joins it at once.
       */
      helperCallId: string;
      /** The name that the user gave themself. */
      userName: string;
      /** A JPEG of the user, in base64url without padding. */
      userPhoto?: string;
    }
  | { type: "ready"; remoteSupportSessionId: string }
  | { type: "offer"; remoteSupportSessionId: string; sdp: string }
  | { type: "answer"; remoteSupportSessionId: string; sdp: string }
  | { type: "end"; remoteSupportSessionId: string }
  | {
      type: "call";
      helperCallId: string;
      /** When it was sent, in integer milliseconds since the Unix epoch. */
      sentAt: number;
    }
  | { type: "hangUp"; helperCallId: string }
  | { type: "ringing"; helperCallId: string }
  | { type: "busy"; helperCallId: string }
  | { type: "declined"; helperCallId: string }
  | { type: "notAnswered"; helperCallId: string };

export default RoomContent;
