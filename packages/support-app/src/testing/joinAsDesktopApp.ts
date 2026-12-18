import { RoomKeys } from "../generated/support-wasm/cyrano_support_wasm.js";
import type { SupportKey } from "../generated/support-wasm/cyrano_support_wasm.js";
import type RoomContent from "../room/RoomContent.ts";
import type FakeRelayServer from "./FakeRelayServer.ts";

/**
 * Joins the room of `supportKey` on `fakeRelayServer` as the desktop app does,
 * opening for `onContent` each content that the support app sends, and returns
 * the function that seals and sends the desktop app's. It runs in Node as in
 * the browser.
 */
export default function joinAsDesktopApp(
  fakeRelayServer: FakeRelayServer,
  supportKey: SupportKey,
  onContent: (content: RoomContent) => void,
): (content: RoomContent) => void {
  const desktopAppRoomKeys = new RoomKeys(supportKey);
  const sendMessage = fakeRelayServer.joinRoomAsDesktopApp(
    desktopAppRoomKeys.joinToken(),
    (message) =>
      onContent(
        JSON.parse(
          desktopAppRoomKeys.open("desktopApp", message),
        ) as RoomContent,
      ),
  );
  return (content) =>
    sendMessage(desktopAppRoomKeys.seal("desktopApp", JSON.stringify(content)));
}
