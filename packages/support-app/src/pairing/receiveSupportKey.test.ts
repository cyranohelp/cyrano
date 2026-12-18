import { afterEach, expect, it, vi } from "vitest";
import {
  DesktopAppPairing,
  SupportKey,
} from "../generated/support-wasm/cyrano_support_wasm.js";
import connectRelayClient from "../relayServer/connectRelayClient.ts";
import FakeRelayServer from "../testing/FakeRelayServer.ts";
import pairAsDesktopApp from "../testing/pairAsDesktopApp.ts";
import receiveSupportKey from "./receiveSupportKey.ts";

afterEach(() => {
  vi.useRealTimers();
});

it("receives the support key that the desktop app gives by pairing with the code", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const { pairingCode } = pairAsDesktopApp(fakeRelayServer, supportKey, "Rosa");

  // Exercise
  const receivedSupportKey = await receiveSupportKey(pairingCode, () =>
    connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
  );

  // Verify
  expect(receivedSupportKey.supportKeyText).toBe(supportKey.toText());
});

it("receives the name of the user who gives the support key", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const { pairingCode } = pairAsDesktopApp(
    fakeRelayServer,
    SupportKey.generate(),
    "Rosa",
  );

  // Exercise
  const receivedSupportKey = await receiveSupportKey(pairingCode, () =>
    connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
  );

  // Verify
  expect(receivedSupportKey.userName).toBe("Rosa");
});

it("receives the photo of the user who gives the support key", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const { pairingCode } = pairAsDesktopApp(
    fakeRelayServer,
    SupportKey.generate(),
    "Rosa",
    "_9j_4A",
  );

  // Exercise
  const receivedSupportKey = await receiveSupportKey(pairingCode, () =>
    connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
  );

  // Verify
  expect(receivedSupportKey.userPhoto).toBe("_9j_4A");
});

it("receives no photo from a user who has none", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const { pairingCode } = pairAsDesktopApp(
    fakeRelayServer,
    SupportKey.generate(),
    "Rosa",
  );

  // Exercise
  const receivedSupportKey = await receiveSupportKey(pairingCode, () =>
    connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
  );

  // Verify
  expect(receivedSupportKey.userPhoto).toBeNull();
});

it("tells the desktop app that the support key arrived", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const { pairingCode, desktopAppSteps } = pairAsDesktopApp(
    fakeRelayServer,
    SupportKey.generate(),
    "Rosa",
  );

  // Exercise
  await receiveSupportKey(pairingCode, () =>
    connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
  );

  // Verify
  await expect.poll(() => desktopAppSteps).toEqual(["send", "keyReceived"]);
});

it("fails with a wrong code when the code's last six digits differ", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const { pairingCode } = pairAsDesktopApp(
    fakeRelayServer,
    SupportKey.generate(),
    "Rosa",
  );
  const wrongCode = pairingCode.endsWith("0")
    ? `${pairingCode.slice(0, -1)}1`
    : `${pairingCode.slice(0, -1)}0`;

  // Exercise
  const receivedKey = receiveSupportKey(wrongCode, () =>
    connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
  );

  // Verify
  await expect(receivedKey).rejects.toMatchObject({ reason: "wrongCode" });
});

it("closes the nameplate when the code is wrong", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const { pairingCode } = pairAsDesktopApp(
    fakeRelayServer,
    SupportKey.generate(),
    "Rosa",
  );
  const wrongCode = pairingCode.endsWith("0")
    ? `${pairingCode.slice(0, -1)}1`
    : `${pairingCode.slice(0, -1)}0`;

  // Exercise
  await receiveSupportKey(wrongCode, () =>
    connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
  ).catch(() => undefined);

  // Verify
  await expect
    .poll(() => fakeRelayServer.requests.at(-1))
    .toMatchObject({
      type: "closeNameplate",
      nameplate: pairingCode.slice(0, 3),
    });
});

it("fails with an unknown code when no desktop app shows the code's nameplate", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();

  // Exercise
  const receivedKey = receiveSupportKey("421 234 567", () =>
    connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
  );

  // Verify
  await expect(receivedKey).rejects.toMatchObject({ reason: "unknownCode" });
});

it("closes the nameplate once the support key arrived", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const { pairingCode } = pairAsDesktopApp(
    fakeRelayServer,
    SupportKey.generate(),
    "Rosa",
  );

  // Exercise
  await receiveSupportKey(pairingCode, () =>
    connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
  );

  // Verify
  await expect
    .poll(() => fakeRelayServer.requests.at(-1))
    .toMatchObject({
      type: "closeNameplate",
      nameplate: pairingCode.slice(0, 3),
    });
});

it("fails as interrupted when the desktop app does not answer within 60 seconds", async () => {
  // Setup mocks
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });

  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const desktopAppNameplate = fakeRelayServer.openNameplateAsDesktopApp(
    () => undefined,
  );

  // Exercise
  const pairingFailure = receiveSupportKey(
    `${desktopAppNameplate.nameplate} 123 456`,
    () => connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
  ).catch((error: unknown) => error);
  await vi.advanceTimersByTimeAsync(60_000);

  // Verify
  expect(await pairingFailure).toMatchObject({ reason: "interrupted" });
});

it("receives the support key when the desktop app closes the nameplate before its receipt is confirmed", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  let desktopAppPairing: DesktopAppPairing | null = null;
  const desktopAppNameplate = fakeRelayServer.openNameplateAsDesktopApp(
    (payload) => {
      const step = desktopAppPairing!.receive(payload);
      if (step.kind === "send") {
        desktopAppNameplate.send(step.payload!);
        desktopAppNameplate.close();
      }
    },
  );
  desktopAppPairing = new DesktopAppPairing(
    desktopAppNameplate.nameplate,
    supportKey,
    "Rosa",
  );
  desktopAppNameplate.send(desktopAppPairing.startPayload());

  // Exercise
  const receivedSupportKey = await receiveSupportKey(
    desktopAppPairing.pairingCode(),
    () => connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
  );

  // Verify
  expect(receivedSupportKey.supportKeyText).toBe(supportKey.toText());
});

it("fails with a wrong code when the desktop app's encapsulation key is changed on the way", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  let desktopAppPairing: DesktopAppPairing | null = null;
  const desktopAppNameplate = fakeRelayServer.openNameplateAsDesktopApp(
    (payload) => {
      const step = desktopAppPairing!.receive(payload);
      if (step.kind === "send") {
        desktopAppNameplate.send(step.payload!);
      }
    },
  );
  desktopAppPairing = new DesktopAppPairing(
    desktopAppNameplate.nameplate,
    SupportKey.generate(),
    "Rosa",
  );

  // Exercise
  desktopAppNameplate.send(
    withFieldChanged(desktopAppPairing.startPayload(), "encapsulationKey"),
  );
  const receivedKey = receiveSupportKey(desktopAppPairing.pairingCode(), () =>
    connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
  );

  // Verify
  await expect(receivedKey).rejects.toMatchObject({ reason: "wrongCode" });
});

it("fails with a wrong code when the support app's ciphertext is changed on the way", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  let desktopAppPairing: DesktopAppPairing | null = null;
  const desktopAppNameplate = fakeRelayServer.openNameplateAsDesktopApp(
    (payload) => {
      const step = desktopAppPairing!.receive(
        withFieldChanged(payload, "ciphertext"),
      );
      if (step.kind === "send") {
        desktopAppNameplate.send(step.payload!);
      }
    },
  );
  desktopAppPairing = new DesktopAppPairing(
    desktopAppNameplate.nameplate,
    SupportKey.generate(),
    "Rosa",
  );
  desktopAppNameplate.send(desktopAppPairing.startPayload());

  // Exercise
  const receivedKey = receiveSupportKey(desktopAppPairing.pairingCode(), () =>
    connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
  );

  // Verify
  await expect(receivedKey).rejects.toMatchObject({ reason: "wrongCode" });
});

/**
 * `payload` with one character changed in the middle of its base64url field
 * `field`, as someone on the way could send it: a few of its bits change, and
 * the text stays canonical base64url.
 */
function withFieldChanged(payload: string, field: string): string {
  const payloadJson = JSON.parse(payload) as Record<string, string>;
  const fieldText = payloadJson[field]!;
  const middle = Math.floor(fieldText.length / 2);
  const changedCharacter = fieldText[middle] === "A" ? "B" : "A";
  payloadJson[field] =
    fieldText.slice(0, middle) + changedCharacter + fieldText.slice(middle + 1);
  return JSON.stringify(payloadJson);
}
