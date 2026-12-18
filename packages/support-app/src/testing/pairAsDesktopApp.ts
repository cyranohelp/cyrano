import { DesktopAppPairing } from "../generated/support-wasm/cyrano_support_wasm.js";
import type { SupportKey } from "../generated/support-wasm/cyrano_support_wasm.js";
import type FakeRelayServer from "./FakeRelayServer.ts";

/**
 * Plays the desktop app of the user of `userName` and of `userPhoto`, in
 * base64url, if any, that gives `supportKey` by pairing on a nameplate of
 * `fakeRelayServer`, and returns its pairing code and the steps that it took.
 * It runs in Node as in the browser.
 */
export default function pairAsDesktopApp(
  fakeRelayServer: FakeRelayServer,
  supportKey: SupportKey,
  userName: string,
  userPhoto?: string,
): { pairingCode: string; desktopAppSteps: string[] } {
  const desktopAppSteps: string[] = [];
  let desktopAppPairing: DesktopAppPairing | null = null;
  const desktopAppNameplate = fakeRelayServer.openNameplateAsDesktopApp(
    (payload) => {
      const step = desktopAppPairing!.receive(payload);
      desktopAppSteps.push(step.kind);
      if (step.kind === "send") {
        desktopAppNameplate.send(step.payload!);
      }
    },
  );
  desktopAppPairing = new DesktopAppPairing(
    desktopAppNameplate.nameplate,
    supportKey,
    userName,
    userPhoto,
  );
  desktopAppNameplate.send(desktopAppPairing.startPayload());
  return { pairingCode: desktopAppPairing.pairingCode(), desktopAppSteps };
}
