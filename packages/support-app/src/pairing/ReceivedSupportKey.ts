/**
 * What pairing gives: the support key, and the name and photo of the user who
 * gave it.
 */
interface ReceivedSupportKey {
  /** The key's text form, for the password manager. */
  supportKeyText: string;
  /** The name that the user gave themself, under which the key is saved. */
  userName: string;
  /** A JPEG of the user, in base64url without padding, or null without one. */
  userPhoto: string | null;
}

export default ReceivedSupportKey;
