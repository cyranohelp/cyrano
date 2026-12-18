import type { RoomKeys } from "../generated/support-wasm/cyrano_support_wasm.js";
import connectRelayClient from "../relayServer/connectRelayClient.ts";
import type RelayClient from "../relayServer/RelayClient.ts";
import RelayConnection from "../relayServer/RelayConnection.ts";
import RelayFailure from "../relayServer/RelayFailure.ts";
import type RelaySocket from "../relayServer/RelaySocket.ts";
import type RemoteSupportSessionSignaling from "../remoteSupportSession/RemoteSupportSessionSignaling.ts";
import photoBlob from "./photoBlob.ts";
import type RoomContent from "./RoomContent.ts";
import type RoomState from "./RoomState.ts";

interface Options {
  /** The room's keys, which the room frees once it stops. */
  roomKeys: RoomKeys;
  /** The name under which the helper saved the support key. */
  savedName: string;
  /**
   * The user's photo that the support app saved beside that name, in base64url,
   * or null without one: the room shows both until an `open` comes.
   */
  savedUserPhoto: string | null;
  /**
   * Called with the photo of each `open` that differs from the one before, or
   * with null when an `open` has none, so that the support app saves it.
   */
  onUserPhotoChange?: (userPhoto: string | null) => void;
  relayUrl: string;
  openSocket?: (url: string) => RelaySocket;
}

/**
 * The support app in the room of a support key, while it is unlocked: it joins
 * the room on every connection, carries the signaling of the helper calls that
 * the helper makes and of the remote support sessions that answer them, and
 * keeps the user's name and photo as each `open` gives them.
 */
export default class Room implements RemoteSupportSessionSignaling {
  state: RoomState;
  #roomKeys: RoomKeys;
  #relayConnection: RelayConnection;
  /**
   * The user's photo as the latest `open` carried it, or as the support app
   * saved it before any came, in base64url.
   */
  #userPhoto: string | undefined;
  #onUserPhotoChange: ((userPhoto: string | null) => void) | undefined;
  #contentListeners = new Set<(content: RoomContent) => void>();
  #listeners = new Set<() => void>();

  constructor({
    roomKeys,
    savedName,
    savedUserPhoto,
    onUserPhotoChange,
    relayUrl,
    openSocket,
  }: Options) {
    this.#roomKeys = roomKeys;
    this.#userPhoto = savedUserPhoto ?? undefined;
    this.#onUserPhotoChange = onUserPhotoChange;
    this.#relayConnection = new RelayConnection(
      () => connectRelayClient(relayUrl, openSocket),
      (relayClient) => this.#join(relayClient),
    );
    this.state = {
      connectionState: this.#relayConnection.state,
      userProfile: {
        name: savedName,
        photoUrl:
          savedUserPhoto === null
            ? null
            : URL.createObjectURL(photoBlob(savedUserPhoto)),
      },
    };
    this.#relayConnection.onStateChange(() =>
      this.#setState({
        ...this.state,
        connectionState: this.#relayConnection.state,
      }),
    );
  }

  start(): void {
    this.#relayConnection.start();
  }

  /** Tries to connect at once if it waits to try again. */
  connectNow(): void {
    this.#relayConnection.connectNow();
  }

  /** Leaves the room and forgets its keys, as when the support app locks. */
  stop(): void {
    this.#relayConnection.stop();
    this.#roomKeys.free();
    if (this.state.userProfile.photoUrl !== null) {
      URL.revokeObjectURL(this.state.userProfile.photoUrl);
    }
  }

  /** For `useSyncExternalStore`: calls `listener` at each new state. */
  subscribe = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => this.#listeners.delete(listener);
  };

  /**
   * Seals `content` and sends it to the desktop app. Fails at once while the
   * room has no connection: sent on the next one, it could arrive stale.
   */
  async send(content: RoomContent): Promise<void> {
    const relayClient = this.#relayConnection.openRelayClient;
    if (relayClient === null) {
      throw new RelayFailure("connectionClosed", "the room has no connection");
    }
    await relayClient.send(
      this.#roomKeys.seal("supportApp", JSON.stringify(content)),
    );
  }

  /** Calls `listener` with the content of each room message of the desktop app. */
  onContent(listener: (content: RoomContent) => void): () => void {
    this.#contentListeners.add(listener);
    return () => this.#contentListeners.delete(listener);
  }

  async #join(relayClient: RelayClient): Promise<void> {
    relayClient.onPassedMessage((passedMessage) => {
      if (passedMessage.type === "message") {
        this.#receive(passedMessage.message);
      }
    });
    await relayClient.joinRoom(this.#roomKeys.joinToken());
  }

  #receive(message: string): void {
    let content: RoomContent;
    try {
      // The bindings checked the content against the protocol.
      content = JSON.parse(
        this.#roomKeys.open("supportApp", message),
      ) as RoomContent;
    } catch (error) {
      console.warn("A room message does not open.", error);
      return;
    }
    for (const listener of this.#contentListeners) {
      listener(content);
    }
    if (content.type === "open") {
      this.#receiveUserProfile(content.userName, content.userPhoto);
    }
  }

  /**
   * Publishes the user's name and photo of an `open` when they changed, with a
   * new object URL for a new photo, which it passes on to be saved: an `open`
   * without a photo means that the user has none.
   */
  #receiveUserProfile(userName: string, userPhoto: string | undefined): void {
    const userProfile = this.state.userProfile;
    if (userProfile.name === userName && this.#userPhoto === userPhoto) {
      return;
    }
    let { photoUrl } = userProfile;
    if (this.#userPhoto !== userPhoto) {
      if (photoUrl !== null) {
        URL.revokeObjectURL(photoUrl);
      }
      photoUrl =
        userPhoto === undefined
          ? null
          : URL.createObjectURL(photoBlob(userPhoto));
      this.#userPhoto = userPhoto;
      this.#onUserPhotoChange?.(userPhoto ?? null);
    }
    this.#setState({
      ...this.state,
      userProfile: { name: userName, photoUrl },
    });
  }

  #setState(state: RoomState): void {
    this.state = state;
    for (const listener of this.#listeners) {
      listener();
    }
  }
}
