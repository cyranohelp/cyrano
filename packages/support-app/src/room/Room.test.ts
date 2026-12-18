import { afterEach, expect, it, vi } from "vitest";
import {
  RoomKeys,
  SupportKey,
} from "../generated/support-wasm/cyrano_support_wasm.js";
import RelayFailure from "../relayServer/RelayFailure.ts";
import FakeRelayServer from "../testing/FakeRelayServer.ts";
import joinAsDesktopApp from "../testing/joinAsDesktopApp.ts";
import Room from "./Room.ts";
import type RoomContent from "./RoomContent.ts";

afterEach(() => {
  vi.useRealTimers();
});

it("keeps the user's name that the desktop app's open carries", async () => {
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

  // Exercise
  sendToSupportApp({
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    helperCallId: "SGVscGVyQ2FsbC1pZC0wMQ",
    userName: "Rosa Bianchi",
  });

  // Verify
  await expect
    .poll(() => room.state.userProfile)
    .toEqual({ name: "Rosa Bianchi", photoUrl: null });
});

it("shows the user's photo that the desktop app's open carries", async () => {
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

  // Exercise
  sendToSupportApp({
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    helperCallId: "SGVscGVyQ2FsbC1pZC0wMQ",
    userName: "Rosa",
    userPhoto: "_9j_4A",
  });

  // Verify
  await expect.poll(() => room.state.userProfile.photoUrl).toMatch(/^blob:/u);
});

it("shows the user's photo saved beside their name before any open comes", async () => {
  // Exercise
  const room = new Room({
    roomKeys: new RoomKeys(SupportKey.generate()),
    savedName: "Rosa",
    savedUserPhoto: "_9j_4A",
    relayUrl: "ws://relay.test",
    openSocket: new FakeRelayServer().openSocket,
  });

  // Verify
  expect(room.state.userProfile.photoUrl).toMatch(/^blob:/u);
});

it("passes on to be saved the user's new photo that the desktop app's open carries", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const changedUserPhotos: (string | null)[] = [];
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: "_9j_4A",
    onUserPhotoChange: (userPhoto) => changedUserPhotos.push(userPhoto),
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));

  // Exercise
  sendToSupportApp({
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    helperCallId: "SGVscGVyQ2FsbC1pZC0wMQ",
    userName: "Rosa",
    userPhoto: "_9j_4Q",
  });

  // Verify
  await expect.poll(() => changedUserPhotos).toEqual(["_9j_4Q"]);
});

it("passes on nothing to be saved when the desktop app's open carries the saved photo", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const sendToSupportApp = joinAsDesktopApp(
    fakeRelayServer,
    supportKey,
    () => undefined,
  );
  const changedUserPhotos: (string | null)[] = [];
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: "_9j_4A",
    onUserPhotoChange: (userPhoto) => changedUserPhotos.push(userPhoto),
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));
  const receivedContents: RoomContent[] = [];
  room.onContent((content) => receivedContents.push(content));

  // Exercise
  sendToSupportApp({
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    helperCallId: "SGVscGVyQ2FsbC1pZC0wMQ",
    userName: "Rosa",
    userPhoto: "_9j_4A",
  });
  // The room passes on each content as it handles it.
  await vi.waitFor(() => expect(receivedContents).toHaveLength(1));

  // Verify
  expect(changedUserPhotos).toEqual([]);
});

it("passes the desktop app's contents on to the remote support session's listener", async () => {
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
  const receivedContents: RoomContent[] = [];
  room.onContent((content) => receivedContents.push(content));

  // Exercise
  sendToSupportApp({
    type: "offer",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    sdp: "v=0",
  });

  // Verify
  await expect
    .poll(() => receivedContents)
    .toEqual([
      {
        type: "offer",
        remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
        sdp: "v=0",
      },
    ]);
});

it("sends the remote support session's contents to the desktop app", async () => {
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

  // Exercise
  await room.send({
    type: "ready",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
  });

  // Verify
  await expect
    .poll(() => receivedContents)
    .toEqual([
      {
        type: "ready",
        remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
      },
    ]);
});

it("refuses at once to send while the room has no connection", async () => {
  // Setup SUT
  const room = new Room({
    roomKeys: new RoomKeys(SupportKey.generate()),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: new FakeRelayServer().openSocket,
  });

  // Exercise
  const sent = room.send({
    type: "ready",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
  });

  // Verify
  await expect(sent).rejects.toThrow(RelayFailure);
});

it("joins the room again after the connection drops", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const room = new Room({
    roomKeys: new RoomKeys(supportKey),
    savedName: "Rosa",
    savedUserPhoto: null,
    relayUrl: "ws://relay.test",
    openSocket: fakeRelayServer.openSocket,
  });
  room.start();
  await vi.waitFor(() => expect(room.state.connectionState).toBe("connected"));

  // Exercise
  fakeRelayServer.dropConnections();

  // Verify
  await vi.waitFor(
    () =>
      expect(
        fakeRelayServer.requests.filter(({ type }) => type === "joinRoom"),
      ).toEqual([
        expect.objectContaining({
          joinToken: new RoomKeys(supportKey).joinToken(),
        }),
        expect.objectContaining({
          joinToken: new RoomKeys(supportKey).joinToken(),
        }),
      ]),
    { timeout: 3_000 },
  );
});
