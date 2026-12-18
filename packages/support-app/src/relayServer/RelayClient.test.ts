import { afterEach, expect, it, vi } from "vitest";
import FakeRelayServer from "../testing/FakeRelayServer.ts";
import connectRelayClient from "./connectRelayClient.ts";
import RelayClient from "./RelayClient.ts";
import RelayFailure from "./RelayFailure.ts";

afterEach(() => {
  vi.useRealTimers();
});

it("passes a room message to the room's other connection", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const relayClient = await connectRelayClient(
    "ws://relay.test",
    fakeRelayServer.openSocket,
  );
  const desktopAppMessages: string[] = [];
  fakeRelayServer.joinRoomAsDesktopApp("Sm9pbi10b2tlbg", (message) =>
    desktopAppMessages.push(message),
  );
  await relayClient.joinRoom("Sm9pbi10b2tlbg");

  // Exercise
  await relayClient.send("AQID");

  // Verify
  await expect.poll(() => desktopAppMessages).toEqual(["AQID"]);
});

it("passes a room message of the room's other connection on to its listener", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const relayClient = await connectRelayClient(
    "ws://relay.test",
    fakeRelayServer.openSocket,
  );
  const sendAsDesktopApp = fakeRelayServer.joinRoomAsDesktopApp(
    "Sm9pbi10b2tlbg",
    () => undefined,
  );
  await relayClient.joinRoom("Sm9pbi10b2tlbg");
  const received = new Promise((resolve) => {
    relayClient.onPassedMessage(resolve);
  });

  // Exercise
  sendAsDesktopApp("AQID");

  // Verify
  expect(await received).toEqual({ type: "message", message: "AQID" });
});

it("says that it cannot join a nameplate that no one opened", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const relayClient = await connectRelayClient(
    "ws://relay.test",
    fakeRelayServer.openSocket,
  );

  // Exercise
  const joined = await relayClient.joinNameplate("42");

  // Verify
  expect(joined).toBe(false);
});

it("rejects a request with the code of the server's error", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const relayClient = await connectRelayClient(
    "ws://relay.test",
    fakeRelayServer.openSocket,
  );

  // Exercise
  fakeRelayServer.answerNextRequestWith = {
    type: "error",
    code: "serverError",
    message: "the table is unavailable",
  };
  const pendingRequest = relayClient.joinRoom("Sm9pbi10b2tlbg");

  // Verify
  await expect(pendingRequest).rejects.toEqual(
    new RelayFailure("serverError", "the table is unavailable"),
  );
});

it("rejects a join with roomFull when the server answers that the room is full", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const relayClient = await connectRelayClient(
    "ws://relay.test",
    fakeRelayServer.openSocket,
  );

  // Exercise
  fakeRelayServer.answerNextRequestWith = { type: "roomFull" };
  const pendingRequest = relayClient.joinRoom("Sm9pbi10b2tlbg");

  // Verify
  await expect(pendingRequest).rejects.toThrow("roomFull");
});

it("rejects the pending requests when the connection closes", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const relayClient = await connectRelayClient(
    "ws://relay.test",
    fakeRelayServer.openSocket,
  );

  // Exercise
  const pendingRequest = relayClient.send("AQID");
  relayClient.close();

  // Verify
  await expect(pendingRequest).rejects.toEqual(
    new RelayFailure("connectionClosed", "the client closed the connection"),
  );
});

it("refuses a request over the relay server's 32 KB without sending it", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const relayClient = await connectRelayClient(
    "ws://relay.test",
    fakeRelayServer.openSocket,
  );

  // Exercise
  const send = relayClient.send("A".repeat(33 * 1024));

  // Verify
  await expect(send).rejects.toThrow("messageTooLarge");
  expect(fakeRelayServer.requests).toEqual([]);
});

it("closes the connection when a request gets no answer within 15 seconds", async () => {
  // Setup mocks
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });

  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  fakeRelayServer.answering = false;
  const relayClient = new RelayClient(
    fakeRelayServer.openSocket("ws://relay.test"),
  );
  let closed = false;
  relayClient.onClose(() => {
    closed = true;
  });
  const pendingRequest = relayClient.send("AQID");

  // Exercise
  vi.advanceTimersByTime(15_000);

  // Verify
  await expect(pendingRequest).rejects.toThrow("connectionClosed");
  expect(closed).toBe(true);
});

it("keeps the connection open while a request waits less than 15 seconds for its answer", () => {
  // Setup mocks
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });

  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  fakeRelayServer.answering = false;
  const relayClient = new RelayClient(
    fakeRelayServer.openSocket("ws://relay.test"),
  );
  let closed = false;
  relayClient.onClose(() => {
    closed = true;
  });
  void relayClient.send("AQID");

  // Exercise
  vi.advanceTimersByTime(14_999);

  // Verify
  expect(closed).toBe(false);
});
