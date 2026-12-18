/**
 * The user's own name and photo, as the latest `open` of their desktop app gave
 * them, or as the support app saved them.
 */
interface UserProfile {
  name: string;
  /** An object URL of the photo's JPEG, or null without a photo. */
  photoUrl: string | null;
}

export default UserProfile;
