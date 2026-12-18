/**
 * The desktop app's message on the `microphone` channel, `{ "on" }`: whether
 * the user's microphone is on. Checked field by field, as the data channels
 * cross a boundary: null for anything else, which the remote support session
 * ignores.
 */
export default function parseMicrophoneMessage(
  data: unknown,
): { on: boolean } | null {
  if (typeof data !== "string") {
    return null;
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(data);
  } catch {
    return null;
  }
  if (typeof parsed !== "object" || parsed === null || Array.isArray(parsed)) {
    return null;
  }
  const { on, ...otherFields } = parsed as Record<string, unknown>;
  return typeof on === "boolean" && Object.keys(otherFields).length === 0
    ? { on }
    : null;
}
