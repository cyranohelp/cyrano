import { useState, useSyncExternalStore } from "react";
import type { ReactNode } from "react";
import KeyPages from "./app/KeyPages.tsx";
import defaultOpenMicrophone from "./app/openMicrophone.ts";
import RoomPages from "./app/RoomPages.tsx";
import type SavedNames from "./app/SavedNames.ts";
import {
  RoomKeys,
  SupportKey,
} from "./generated/support-wasm/cyrano_support_wasm.js";
import Header from "./Header.tsx";
import type ReceivedSupportKey from "./pairing/ReceivedSupportKey.ts";
import receiveSupportKey from "./pairing/receiveSupportKey.ts";
import connectRelayClient from "./relayServer/connectRelayClient.ts";
import type RelaySocket from "./relayServer/RelaySocket.ts";
import Room from "./room/Room.ts";

interface Props {
  savedNames: SavedNames;
  relayUrl: string;
  /** A browser's WebSocket unless given another, as tests give a fake one. */
  openSocket?: (url: string) => RelaySocket;
  /**
   * The browser's microphone unless given another, as tests give a tone:
   * headless Chromium's `getUserMedia` never resolves on macOS.
   */
  openMicrophone?: () => Promise<MediaStream>;
}

const NO_SUBSCRIPTION = () => () => undefined;

/**
 * The support app: receiving and saving a support key, unlocking with one, and
 * the room of the user it unlocks, with the helper calls that the helper makes
 * from it and the remote support sessions that answer them, one page at a time.
 * Keys stay in memory: a reload locks it again.
 */
export default function SupportApp({
  savedNames,
  relayUrl,
  openSocket,
  openMicrophone = defaultOpenMicrophone,
}: Props) {
  // The room that the support app is unlocked in, or null while it is locked.
  const [unlockedRoom, setUnlockedRoom] = useState<Room | null>(null);
  // The saved names as the key pages list them: read again whenever the key
  // pages show, after the room may have added a name or changed a photo, and
  // after the helper removes one.
  const [savedNameList, setSavedNameList] = useState(() => savedNames.list());
  const roomState = useSyncExternalStore(
    unlockedRoom?.subscribe ?? NO_SUBSCRIPTION,
    () => unlockedRoom?.state ?? null,
  );

  const unlock = (name: string, supportKey: SupportKey) => {
    savedNames.add(name);
    const room = new Room({
      roomKeys: new RoomKeys(supportKey),
      savedName: name,
      savedUserPhoto: savedNames.userPhoto(name),
      onUserPhotoChange: (userPhoto) =>
        savedNames.setUserPhoto(name, userPhoto),
      relayUrl,
      openSocket,
    });
    supportKey.free();
    room.start();
    setUnlockedRoom(room);
  };

  // Pairing gives the user's photo as it is now, or none.
  const keySaved = ({
    supportKeyText,
    userName,
    userPhoto,
  }: ReceivedSupportKey) => {
    savedNames.setUserPhoto(userName, userPhoto);
    unlock(userName, SupportKey.fromText(supportKeyText));
  };

  const lock = () => {
    unlockedRoom?.stop();
    setUnlockedRoom(null);
    setSavedNameList(savedNames.list());
  };

  const removeSavedName = (name: string) => {
    savedNames.remove(name);
    setSavedNameList(savedNames.list());
  };

  const userProfile = roomState?.userProfile ?? null;

  const inPage = (content: ReactNode) => (
    <div className="app">
      <Header
        userProfile={userProfile}
        offline={roomState?.connectionState === "offline"}
      />
      <main className="main">{content}</main>
    </div>
  );

  if (unlockedRoom === null || roomState === null) {
    return inPage(
      <KeyPages
        savedNames={savedNameList}
        receiveSupportKey={(pairingCode) =>
          receiveSupportKey(pairingCode, () =>
            connectRelayClient(relayUrl, openSocket),
          )
        }
        onKeySaved={keySaved}
        onUnlocked={unlock}
        onRemove={removeSavedName}
      />,
    );
  }
  return (
    <RoomPages
      room={unlockedRoom}
      roomState={roomState}
      userProfile={roomState.userProfile}
      openMicrophone={openMicrophone}
      inPage={inPage}
      onHelpAnother={lock}
    />
  );
}
