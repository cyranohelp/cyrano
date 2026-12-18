/**
 * A name under which the helper saved a support key, with the photo of the user
 * of that key as the support app last received it.
 */
interface SavedName {
  name: string;
  /** A JPEG of the user, in base64url without padding, or null without one. */
  userPhoto: string | null;
}

export default SavedName;
