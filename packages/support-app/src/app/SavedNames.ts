import type SavedName from "./SavedName.ts";

const SAVED_NAMES_KEY = "cyrano-support-app.savedNames";
const USER_PHOTOS_KEY = "cyrano-support-app.userPhotos";

/**
 * The names under which the helper saved support keys in the password manager,
 * kept in the browser's local storage so that the start page lists them, each
 * with the photo of its user, of at most 8 KiB, so that the support app shows
 * it before the user's desktop app sends it again. Only the names and the
 * photos, until the helper removes them: each key stays in the password
 * manager.
 */
export default class SavedNames {
  /** The names, in the order they were first saved, with their photos. */
  list(): SavedName[] {
    const userPhotos = this.#userPhotos();
    return this.#names().map((name) => ({
      name,
      userPhoto: userPhotos.get(name) ?? null,
    }));
  }

  /** Adds `name`, unless the list has it already. */
  add(name: string): void {
    const names = this.#names();
    if (!names.includes(name)) {
      localStorage.setItem(SAVED_NAMES_KEY, JSON.stringify([...names, name]));
    }
  }

  /**
   * Forgets `name` and the photo beside it. The key saved under it stays in the
   * password manager.
   */
  remove(name: string): void {
    const names = this.#names().filter((savedName) => savedName !== name);
    localStorage.setItem(SAVED_NAMES_KEY, JSON.stringify(names));
    this.setUserPhoto(name, null);
  }

  /** The photo of the user saved under `name`, or null without one. */
  userPhoto(name: string): string | null {
    return this.#userPhotos().get(name) ?? null;
  }

  /**
   * Keeps `userPhoto` as the photo of the user saved under `name`, in place of
   * the one before, or forgets it when null: one photo per name.
   */
  setUserPhoto(name: string, userPhoto: string | null): void {
    const userPhotos = this.#userPhotos();
    if (userPhoto === null) {
      userPhotos.delete(name);
    } else {
      userPhotos.set(name, userPhoto);
    }
    localStorage.setItem(USER_PHOTOS_KEY, JSON.stringify([...userPhotos]));
  }

  #names(): string[] {
    const json = localStorage.getItem(SAVED_NAMES_KEY);
    // Only `add` and `remove` write the list, as a JSON array of strings.
    return json === null ? [] : (JSON.parse(json) as string[]);
  }

  #userPhotos(): Map<string, string> {
    const json = localStorage.getItem(USER_PHOTOS_KEY);
    // Only `setUserPhoto` writes them, as a JSON array of pairs of a name and
    // a photo that the bindings checked.
    return new Map(
      json === null ? [] : (JSON.parse(json) as [string, string][]),
    );
  }
}
