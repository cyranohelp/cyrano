import type ServerMessage from "./ServerMessage.ts";

type Fields = Record<string, unknown>;

const isFields = (value: unknown): value is Fields =>
  typeof value === "object" && value !== null && !Array.isArray(value);
const isString = (value: unknown): value is string => typeof value === "string";
const isCount = (value: unknown): value is number =>
  typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
const isRequestIdOrNull = (value: unknown): value is number | null =>
  value === null || isCount(value);

/** Answers that carry nothing but their request's ID. */
const bareAnswerTypes = new Set([
  "roomJoined",
  "roomFull",
  "sent",
  "nameplateJoined",
  "unknownNameplate",
  "nameplateSent",
  "rateLimited",
  "tooLarge",
]);

function parseFields(fields: Fields): ServerMessage | null {
  const { type, requestId } = fields;
  switch (type) {
    case "nameplateClosed":
      return isRequestIdOrNull(requestId) && isString(fields["nameplate"])
        ? { type, requestId, nameplate: fields["nameplate"] }
        : null;
    case "error":
      return isRequestIdOrNull(requestId) &&
        isString(fields["code"]) &&
        isString(fields["message"])
        ? { type, requestId, code: fields["code"], message: fields["message"] }
        : null;
    case "message":
      return isString(fields["message"])
        ? { type, message: fields["message"] }
        : null;
    case "nameplatePayload":
      return isString(fields["nameplate"]) && isString(fields["payload"])
        ? {
            type,
            nameplate: fields["nameplate"],
            payload: fields["payload"],
          }
        : null;
    default:
      return isString(type) && bareAnswerTypes.has(type) && isCount(requestId)
        ? ({ type, requestId } as ServerMessage)
        : null;
  }
}

/**
 * The relay server's message in `text`, checked field by field: the server is
 * anyone's, so its messages cross a boundary. Null for anything that is not one
 * of the protocol's messages, which the client ignores.
 */
export default function parseServerMessage(text: string): ServerMessage | null {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return null;
  }
  return isFields(parsed) ? parseFields(parsed) : null;
}
