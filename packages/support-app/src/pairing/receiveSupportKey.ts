import { SupportAppPairing } from "../generated/support-wasm/cyrano_support_wasm.js";
import type RelayClient from "../relayServer/RelayClient.ts";
import PairingFailure from "./PairingFailure.ts";
import type ReceivedSupportKey from "./ReceivedSupportKey.ts";

/**
 * How long the pairing may take once the support app joins the nameplate: a
 * desktop app that went offline after showing the code never answers.
 */
const PAIRING_TIMEOUT_MILLISECONDS = 60_000;

/**
 * Receives the support key that a desktop app gives by pairing with
 * `pairingCode`, the nine digits that the helper typed, as
 * `docs/support-protocol.md` specifies: it joins the code's nameplate on a
 * connection of its own, runs the bindings' `SupportAppPairing` on the desktop
 * app's payloads, tells the desktop app that the key arrived, and resolves with
 * the key's text form and the user's name and photo. It rejects with a
 * `PairingFailure`, and always closes the nameplate and the connection.
 */
export default async function receiveSupportKey(
  pairingCode: string,
  connect: () => Promise<RelayClient>,
): Promise<ReceivedSupportKey> {
  let relayClient: RelayClient;
  try {
    relayClient = await connect();
  } catch (error) {
    throw new PairingFailure("interrupted", String(error));
  }
  const supportAppPairing = new SupportAppPairing(pairingCode);
  const nameplate = supportAppPairing.nameplate();
  let pairingTimeout: ReturnType<typeof setTimeout> | undefined;
  try {
    return await new Promise<ReceivedSupportKey>((resolve, reject) => {
      const interrupted = (error: unknown) =>
        reject(new PairingFailure("interrupted", String(error)));
      pairingTimeout = setTimeout(
        () => interrupted("the desktop app did not answer in time"),
        PAIRING_TIMEOUT_MILLISECONDS,
      );
      // The desktop app may close the nameplate as soon as the key's receipt
      // reaches it, before the relay server confirms sending it.
      let keyReceived = false;
      relayClient.onPassedMessage((passedMessage) => {
        if (
          passedMessage.type === "message" ||
          passedMessage.nameplate !== nameplate
        ) {
          return;
        }
        if (passedMessage.type === "nameplateClosed") {
          if (!keyReceived) {
            interrupted("the desktop app closed the nameplate");
          }
          return;
        }
        let step;
        try {
          step = supportAppPairing.receive(passedMessage.payload);
        } catch (error) {
          // A share or a box of another code, a payload changed on the way,
          // or a payload out of turn.
          reject(new PairingFailure("wrongCode", String(error)));
          return;
        }
        const { kind, payload, supportKeyText, userName, userPhoto } = step;
        step.free();
        // The key and the name come with their step, and the photo when the
        // user has one.
        const sent = relayClient.sendNameplate(nameplate, payload);
        switch (kind) {
          case "send":
            sent.catch(interrupted);
            break;
          case "keyReceived":
            keyReceived = true;
            sent.then(
              () =>
                resolve({
                  supportKeyText: supportKeyText!,
                  userName: userName!,
                  userPhoto: userPhoto ?? null,
                }),
              interrupted,
            );
            break;
        }
      });
      relayClient.onClose(() => interrupted("the connection closed"));
      relayClient.joinNameplate(nameplate).then((joined) => {
        if (!joined) {
          reject(new PairingFailure("unknownCode", "no desktop app shows it"));
        }
      }, interrupted);
    });
  } finally {
    clearTimeout(pairingTimeout);
    supportAppPairing.free();
    relayClient
      .closeNameplate(nameplate)
      .catch(() => undefined)
      .finally(() => relayClient.close());
  }
}
