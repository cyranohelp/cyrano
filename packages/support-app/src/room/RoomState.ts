import type RelayConnection from "../relayServer/RelayConnection.ts";
import type UserProfile from "./UserProfile.ts";

/** What the pages show of the room. */
interface RoomState {
  connectionState: RelayConnection["state"];
  /**
   * The user's name and photo as the latest `open` gave them, or as the support
   * app saved them before any came.
   */
  userProfile: UserProfile;
}

export default RoomState;
