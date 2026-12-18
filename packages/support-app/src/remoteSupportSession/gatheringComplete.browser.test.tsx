import { afterEach, expect, it, vi } from "vitest";
import gatheringComplete from "./gatheringComplete.ts";

afterEach(() => {
  vi.useRealTimers();
});

it("resolves 10 seconds after it starts waiting when the gathering never completes", async () => {
  // Setup mocks
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });

  // Setup SUT
  const peerConnection = new RTCPeerConnection();
  let resolved = false;

  // Exercise
  void gatheringComplete(peerConnection).then(() => {
    resolved = true;
  });
  await vi.advanceTimersByTimeAsync(10_000);

  // Verify
  expect(resolved).toBe(true);
});

it("keeps waiting for a gathering that never completes until 10 seconds after it starts", async () => {
  // Setup mocks
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });

  // Setup SUT
  const peerConnection = new RTCPeerConnection();
  let resolved = false;

  // Exercise
  void gatheringComplete(peerConnection).then(() => {
    resolved = true;
  });
  await vi.advanceTimersByTimeAsync(9_999);

  // Verify
  expect(resolved).toBe(false);
});
