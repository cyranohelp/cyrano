import { afterEach, expect, it, vi } from "vitest";
import {
  RoomKeys,
  SupportKey,
} from "../generated/support-wasm/cyrano_support_wasm.js";
import Room from "../room/Room.ts";
import type RoomContent from "../room/RoomContent.ts";
import FakeRelayServer from "../testing/FakeRelayServer.ts";
import joinAsDesktopApp from "../testing/joinAsDesktopApp.ts";
import HelperCall from "./HelperCall.ts";

afterEach(() => {
  vi.useRealTimers();
});

it("sends the desktop app a call with a new helper call's ID and the time it was sent", async () => {
  // Setup mocks
  vi.useFakeTimers({ toFake: ["Date"] });

  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const receivedContents: RoomContent[] = [];
  joinAsDesktopApp(fakeRelayServer, supportKey, (content) =>
    receivedContents.push(content),
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });

  // Exercise
  vi.setSystemTime(1_797_465_600_000);
  await helperCall.start();

  // Verify
  await expect
    .poll(() => receivedContents)
    .toEqual([
      {
        type: "call",
        helperCallId: helperCall.helperCallId,
        sentAt: 1_797_465_600_000,
      },
    ]);
});

it("draws a new ID for each helper call", async () => {
  // Setup SUT
  const room = new Room({
    roomKeys: new RoomKeys(SupportKey.generate()),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: new FakeRelayServer().openSocket,
  });

  // Exercise
  const firstHelperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });
  const secondHelperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });

  // Verify
  expect(firstHelperCall.helperCallId).not.toBe(secondHelperCall.helperCallId);
});

it("rings once the desktop app says that the helper call rings", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });
  await helperCall.start();

  // Exercise
  sendToSupportApp({ type: "ringing", helperCallId: helperCall.helperCallId });

  // Verify
  await expect.poll(() => helperCall.state.phase).toBe("ringing");
});

it("ignores the ringing of another helper call", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const roomContents: RoomContent[] = [];
  room.onContent((content) => roomContents.push(content));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });
  await helperCall.start();

  // Exercise
  sendToSupportApp({
    type: "ringing",
    helperCallId: "Q2FsbC1pZGVudGlmaWVyMQ",
  });

  // Verify
  await vi.waitFor(() => expect(roomContents).toHaveLength(1));
  expect(helperCall.state.phase).toBe("reaching");
});

it("ends busy when the desktop app says that the user is busy", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });
  await helperCall.start();

  // Exercise
  sendToSupportApp({ type: "busy", helperCallId: helperCall.helperCallId });

  // Verify
  await expect.poll(() => helperCall.state.phase).toBe("busy");
});

it("ends declined when the desktop app says that the user declined the helper call", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });
  await helperCall.start();
  sendToSupportApp({ type: "ringing", helperCallId: helperCall.helperCallId });
  await vi.waitFor(() => expect(helperCall.state.phase).toBe("ringing"));

  // Exercise
  sendToSupportApp({ type: "declined", helperCallId: helperCall.helperCallId });

  // Verify
  await expect.poll(() => helperCall.state.phase).toBe("declined");
});

it("ends not answered when the desktop app says that the helper call rang without an answer", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });
  await helperCall.start();
  sendToSupportApp({ type: "ringing", helperCallId: helperCall.helperCallId });
  await vi.waitFor(() => expect(helperCall.state.phase).toBe("ringing"));

  // Exercise
  sendToSupportApp({
    type: "notAnswered",
    helperCallId: helperCall.helperCallId,
  });

  // Verify
  await expect.poll(() => helperCall.state.phase).toBe("notAnswered");
});

it("ends unreachable when the desktop app says nothing within 10 seconds of the helper call", async () => {
  // Setup mocks
  vi.useFakeTimers({
    shouldAdvanceTime: true,
    toFake: ["setTimeout", "clearTimeout"],
  });

  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  joinAsDesktopApp(fakeRelayServer, supportKey, () => undefined);
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });
  await helperCall.start();

  // Exercise
  vi.advanceTimersByTime(10_000);

  // Verify
  expect(helperCall.state.phase).toBe("unreachable");
});

it("ends unreachable when the helper call cannot be sent", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const room = new Room({
    roomKeys: new RoomKeys(SupportKey.generate()),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });

  // Exercise
  await helperCall.start();

  // Verify
  expect(helperCall.state.phase).toBe("unreachable");
});

it("keeps ringing past 10 seconds once the desktop app says that the helper call rings", async () => {
  // Setup mocks
  vi.useFakeTimers({
    shouldAdvanceTime: true,
    toFake: ["setTimeout", "clearTimeout"],
  });

  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });
  await helperCall.start();
  sendToSupportApp({ type: "ringing", helperCallId: helperCall.helperCallId });
  await vi.waitFor(() => expect(helperCall.state.phase).toBe("ringing"));

  // Exercise
  vi.advanceTimersByTime(74_000);

  // Verify
  expect(helperCall.state.phase).toBe("ringing");
});

it("ends not answered when nothing comes within 75 seconds of the ringing", async () => {
  // Setup mocks
  vi.useFakeTimers({
    shouldAdvanceTime: true,
    toFake: ["setTimeout", "clearTimeout"],
  });

  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });
  await helperCall.start();
  sendToSupportApp({ type: "ringing", helperCallId: helperCall.helperCallId });
  await vi.waitFor(() => expect(helperCall.state.phase).toBe("ringing"));

  // Exercise
  vi.advanceTimersByTime(75_000);

  // Verify
  expect(helperCall.state.phase).toBe("notAnswered");
});

it("sends the desktop app a hang-up when the helper hangs up", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const receivedContents: RoomContent[] = [];
  joinAsDesktopApp(fakeRelayServer, supportKey, (content) =>
    receivedContents.push(content),
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });
  await helperCall.start();

  // Exercise
  helperCall.hangUp();

  // Verify
  await expect
    .poll(() => receivedContents.at(-1))
    .toEqual({ type: "hangUp", helperCallId: helperCall.helperCallId });
});

it("passes on the remote support session whose open answers the helper call", async () => {
  // Setup mocks
  const onAnswer = vi.fn();

  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: onAnswer,
  });
  await helperCall.start();

  // Exercise
  sendToSupportApp({
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    userName: "Rosa",
    helperCallId: helperCall.helperCallId,
  });

  // Verify
  await vi.waitFor(() =>
    expect(onAnswer).toHaveBeenCalledWith("U2Vzc2lvbi1pZGVudC0wMQ", null),
  );
});

it("answers once when the desktop app sends the open again", async () => {
  // Setup mocks
  const onAnswer = vi.fn();

  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: onAnswer,
  });
  await helperCall.start();

  // Exercise
  const open: RoomContent = {
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    userName: "Rosa",
    helperCallId: helperCall.helperCallId,
  };
  sendToSupportApp(open);
  sendToSupportApp(open);
  await vi.waitFor(() => expect(onAnswer).toHaveBeenCalled());
  // After the second open, which the fake relay server delivers in order.
  await new Promise((resolve) => setTimeout(resolve));

  // Verify
  expect(onAnswer).toHaveBeenCalledTimes(1);
});

it("ends answered when an open answers the helper call", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });
  await helperCall.start();

  // Exercise
  sendToSupportApp({
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    userName: "Rosa",
    helperCallId: helperCall.helperCallId,
  });

  // Verify
  await expect.poll(() => helperCall.state.phase).toBe("answered");
});

it("does not take an open that names another helper call for its answer", async () => {
  // Setup mocks
  const onAnswer = vi.fn();

  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: onAnswer,
  });
  await helperCall.start();

  // Exercise
  sendToSupportApp({
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    helperCallId: "SGVscGVyQ2FsbC1pZC0wMQ",
    userName: "Rosa Bianchi",
  });
  // The room handles the open, whose name it shows, as it passes it on.
  await vi.waitFor(() =>
    expect(room.state.userProfile.name).toBe("Rosa Bianchi"),
  );

  // Verify
  expect(onAnswer).not.toHaveBeenCalled();
});

it("ignores what the desktop app says about the helper call once the helper hung up", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const roomContents: RoomContent[] = [];
  room.onContent((content) => roomContents.push(content));
  const helperCall = new HelperCall({
    signaling: room,
    microphone: null,
    onAnswer: () => undefined,
  });
  await helperCall.start();
  helperCall.hangUp();

  // Exercise
  sendToSupportApp({ type: "declined", helperCallId: helperCall.helperCallId });

  // Verify
  await vi.waitFor(() => expect(roomContents).toHaveLength(1));
  expect(helperCall.state.phase).toBe("hungUp");
});
