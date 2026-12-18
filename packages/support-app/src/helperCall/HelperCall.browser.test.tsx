import { expect, it, vi } from "vitest";
import FakeDesktopApp from "../testing/FakeDesktopApp.ts";
import toneMicrophone from "../testing/toneMicrophone.ts";
import HelperCall from "./HelperCall.ts";

it("stops the helper's microphone when the user declines the helper call", async () => {
  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  const microphone = toneMicrophone();
  const helperCall = new HelperCall({
    signaling: fakeDesktopApp.signaling,
    microphone,
    onAnswer: () => undefined,
  });
  await helperCall.start();

  // Exercise
  fakeDesktopApp.sendAboutHelperCall("declined");

  // Verify
  expect(microphone.getTracks().map((track) => track.readyState)).toEqual([
    "ended",
  ]);
});

it("stops the helper's microphone when the helper hangs up", async () => {
  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  const microphone = toneMicrophone();
  const helperCall = new HelperCall({
    signaling: fakeDesktopApp.signaling,
    microphone,
    onAnswer: () => undefined,
  });
  await helperCall.start();

  // Exercise
  helperCall.hangUp();

  // Verify
  expect(microphone.getTracks().map((track) => track.readyState)).toEqual([
    "ended",
  ]);
});

it("hands the helper's microphone, still live, to the remote support session that answers the helper call", async () => {
  // Setup mocks
  const onAnswer = vi.fn();

  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  const microphone = toneMicrophone();
  const helperCall = new HelperCall({
    signaling: fakeDesktopApp.signaling,
    microphone,
    onAnswer,
  });
  await helperCall.start();

  // Exercise
  fakeDesktopApp.sendToSupportApp({
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    userName: "Rosa",
    helperCallId: fakeDesktopApp.helperCallId,
  });

  // Verify
  expect(onAnswer).toHaveBeenCalledWith("U2Vzc2lvbi1pZGVudC0wMQ", microphone);
  expect(microphone.getTracks().map((track) => track.readyState)).toEqual([
    "live",
  ]);
});
