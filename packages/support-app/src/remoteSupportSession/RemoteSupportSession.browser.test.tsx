import { afterEach, expect, it, vi } from "vitest";
import {
  RoomKeys,
  SupportKey,
} from "../generated/support-wasm/cyrano_support_wasm.js";
import Room from "../room/Room.ts";
import FakeDesktopApp from "../testing/FakeDesktopApp.ts";
import FakeRelayServer from "../testing/FakeRelayServer.ts";
import toneMicrophone from "../testing/toneMicrophone.ts";
import RemoteSupportSession from "./RemoteSupportSession.ts";

afterEach(() => {
  vi.useRealTimers();
});

it("connects to the desktop app that offers the remote support session, and receives its screen", async () => {
  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: fakeDesktopApp.signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  await remoteSupportSession.start();

  // Verify
  await vi.waitFor(
    () => expect(remoteSupportSession.state.phase).toBe("connected"),
    {
      timeout: 10_000,
    },
  );
  expect(remoteSupportSession.remoteStream.getVideoTracks()).toHaveLength(1);
});

it("sends the rectangle that the helper points at to the desktop app, in fractions of the video", async () => {
  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: fakeDesktopApp.signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  await remoteSupportSession.start();
  await vi.waitFor(
    () => expect(remoteSupportSession.state.phase).toBe("connected"),
    {
      timeout: 10_000,
    },
  );

  // Exercise
  remoteSupportSession.pointAt({ x: 0.25, y: 0.5, width: 0.125, height: 0 });

  // Verify
  // The desktop app points where the last message says, however many times
  // it arrives: the support app sends it again whenever the channel opens.
  await vi.waitFor(() =>
    expect(fakeDesktopApp.pointerMessages.at(-1)).toBe(
      '{"x":0.25,"y":0.5,"width":0.125,"height":0}',
    ),
  );
});

it("tells the desktop app that the helper's microphone is on as the channel opens", async () => {
  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: fakeDesktopApp.signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  await remoteSupportSession.start();

  // Verify
  // The desktop app keeps the last state it is told, however many times: on
  // a slow runner Chromium can open the channel twice, and the support app
  // says its state each time.
  await vi.waitFor(
    () => expect(fakeDesktopApp.microphoneMessages.at(-1)).toBe('{"on":true}'),
    { timeout: 10_000 },
  );
});

it("tells the desktop app when the helper turns their microphone off", async () => {
  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: fakeDesktopApp.signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  await remoteSupportSession.start();
  // The microphone channel is open once the support app has sent its state on
  // it, however many times: this test needs only the channel.
  await vi.waitFor(
    () => expect(fakeDesktopApp.microphoneMessages).toContain('{"on":true}'),
    { timeout: 10_000 },
  );

  // Exercise
  remoteSupportSession.setMicrophoneOn(false);

  // Verify
  // The desktop app keeps the last state it is told, however many times.
  await vi.waitFor(() =>
    expect(fakeDesktopApp.microphoneMessages.at(-1)).toBe('{"on":false}'),
  );
});

it("learns that the user's microphone is off when the desktop app says so", async () => {
  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: fakeDesktopApp.signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  await remoteSupportSession.start();
  // The microphone channel is open once the support app has sent its state on
  // it, however many times: this test needs only the channel.
  await vi.waitFor(
    () => expect(fakeDesktopApp.microphoneMessages).toContain('{"on":true}'),
    { timeout: 10_000 },
  );

  // Exercise
  fakeDesktopApp.sendOnMicrophoneChannel('{"on":false}');

  // Verify
  await vi.waitFor(() =>
    expect(remoteSupportSession.state.userMicrophoneOn).toBe(false),
  );
});

it("connects to the desktop app without a microphone when the helper called without one", async () => {
  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: fakeDesktopApp.signaling,
    microphone: null,
    iceServers: [],
  });

  // Exercise
  await remoteSupportSession.start();

  // Verify
  await vi.waitFor(
    () => expect(remoteSupportSession.state.phase).toBe("connected"),
    { timeout: 10_000 },
  );
});

it("tells the desktop app that the helper's microphone is off as the channel opens when they called without one", async () => {
  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: fakeDesktopApp.signaling,
    microphone: null,
    iceServers: [],
  });

  // Exercise
  await remoteSupportSession.start();

  // Verify
  // The desktop app keeps the last state it is told, however many times: on
  // a slow runner Chromium can open the channel twice, and the support app
  // says its state each time.
  await vi.waitFor(
    () => expect(fakeDesktopApp.microphoneMessages.at(-1)).toBe('{"on":false}'),
    { timeout: 10_000 },
  );
});

it("says the remote support session did not start when the ready cannot be sent", async () => {
  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.connected = false;
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: fakeDesktopApp.signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  await remoteSupportSession.start();

  // Verify
  expect(remoteSupportSession.state.phase).toBe("notStarted");
});

it("says the remote support session did not start when no offer comes within 30 seconds of being ready", async () => {
  // Setup mocks
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });

  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.offering = false;
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: fakeDesktopApp.signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  await remoteSupportSession.start();

  // Exercise
  vi.advanceTimersByTime(30_000);

  // Verify
  expect(remoteSupportSession.state.phase).toBe("notStarted");
});

it("keeps waiting for the offer until 30 seconds after being ready", async () => {
  // Setup mocks
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });

  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.offering = false;
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: fakeDesktopApp.signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  await remoteSupportSession.start();

  // Exercise
  vi.advanceTimersByTime(29_999);

  // Verify
  expect(remoteSupportSession.state.phase).toBe("connecting");
});

it("says the connection was lost when it fails after the media flowed", async () => {
  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: fakeDesktopApp.signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  await remoteSupportSession.start();
  await vi.waitFor(
    () => expect(remoteSupportSession.state.phase).toBe("connected"),
    {
      timeout: 10_000,
    },
  );

  // Exercise
  fakeDesktopApp.peerConnection.close();

  // Verify
  // Chromium takes about 17 seconds to find that the peer is gone.
  await vi.waitFor(
    () => expect(remoteSupportSession.state.phase).toBe("connectionLost"),
    {
      timeout: 30_000,
    },
  );
}, 45_000);

it("ends when the user ends it", async () => {
  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: fakeDesktopApp.signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  await remoteSupportSession.start();
  await vi.waitFor(
    () => expect(remoteSupportSession.state.phase).toBe("connected"),
    {
      timeout: 10_000,
    },
  );

  // Exercise
  fakeDesktopApp.sendToSupportApp({
    type: "end",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
  });

  // Verify
  expect(remoteSupportSession.state.phase).toBe("endedByUser");
});

it("tells the desktop app when the helper ends it", async () => {
  // Setup SUT
  const fakeDesktopApp = new FakeDesktopApp();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: fakeDesktopApp.signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  await remoteSupportSession.start();
  await vi.waitFor(
    () => expect(remoteSupportSession.state.phase).toBe("connected"),
    {
      timeout: 10_000,
    },
  );

  // Exercise
  remoteSupportSession.end();

  // Verify
  expect(fakeDesktopApp.sentContents.at(-1)).toEqual({
    type: "end",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
  });
});

it("connects through the room of the relay server to the desktop app, and receives its screen", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.joinRoom(fakeRelayServer, supportKey);
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: room,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  await remoteSupportSession.start();

  // Verify
  await vi.waitFor(
    () => expect(remoteSupportSession.state.phase).toBe("connected"),
    {
      timeout: 10_000,
    },
  );
  expect(fakeDesktopApp.sentContents.map(({ type }) => type)).toEqual([
    "ready",
    "answer",
  ]);
});

it("ends when the desktop app sends its end through the room", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.joinRoom(fakeRelayServer, supportKey);
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: room,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  await remoteSupportSession.start();
  await vi.waitFor(
    () => expect(remoteSupportSession.state.phase).toBe("connected"),
    {
      timeout: 10_000,
    },
  );

  // Exercise
  fakeDesktopApp.sendToSupportApp({
    type: "end",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
  });

  // Verify
  await vi.waitFor(() =>
    expect(remoteSupportSession.state.phase).toBe("endedByUser"),
  );
});
