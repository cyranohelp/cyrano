/**
 * The JPEG of a user's photo, from its base64url text without padding as the
 * `open` carries it. The bindings checked that it decodes and fits its limit.
 */
export default function photoBlob(userPhoto: string): Blob {
  const base64 = userPhoto.replaceAll("-", "+").replaceAll("_", "/");
  const binary = atob(base64.padEnd(Math.ceil(base64.length / 4) * 4, "="));
  const bytes = Uint8Array.from(binary, (character) => character.charCodeAt(0));
  return new Blob([bytes], { type: "image/jpeg" });
}
