import { expect, it, vi } from "vitest";
import FakeRelayServer from "../testing/FakeRelayServer.ts";
import connectRelayClient from "./connectRelayClient.ts";
import RelayConnection from "./RelayConnection.ts";
import RelayFailure from "./RelayFailure.ts";

it("connects again at once, without going offline, when an established connection closes", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  const relayConnection = new RelayConnection(
    () => connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
    () => Promise.resolve(),
  );
  relayConnection.start();
  await vi.waitFor(() => expect(relayConnection.state).toBe("connected"));
  const states: string[] = [];
  relayConnection.onStateChange(() => states.push(relayConnection.state));

  // Exercise
  fakeRelayServer.dropConnections();

  // Verify
  await expect.poll(() => states).toEqual(["connecting", "connected"]);
});

it("shows offline once an attempt to connect fails", async () => {
  // Setup SUT
  const relayConnection = new RelayConnection(
    () => Promise.reject(new RelayFailure("connectionClosed", "out of reach")),
    () => Promise.resolve(),
  );

  // Exercise
  relayConnection.start();

  // Verify
  await expect.poll(() => relayConnection.state).toBe("offline");
});

it("closes the connection that it is preparing when it stops", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  let preparing = false;
  let closed = false;
  let finishPreparing: () => void = () => undefined;
  const relayConnection = new RelayConnection(
    () => connectRelayClient("ws://relay.test", fakeRelayServer.openSocket),
    (relayClient) => {
      preparing = true;
      relayClient.onClose(() => {
        closed = true;
      });
      return new Promise((resolve) => {
        finishPreparing = () => resolve();
      });
    },
  );
  relayConnection.start();
  await vi.waitFor(() => expect(preparing).toBe(true));

  // Exercise
  relayConnection.stop();
  finishPreparing();

  // Verify
  await expect.poll(() => closed).toBe(true);
});

it("tries to connect at once, without waiting, when told to connect now", async () => {
  // Setup SUT
  const fakeRelayServer = new FakeRelayServer();
  let attempts = 0;
  const relayConnection = new RelayConnection(
    () => {
      attempts += 1;
      return attempts === 1
        ? Promise.reject(new RelayFailure("connectionClosed", "out of reach"))
        : connectRelayClient("ws://relay.test", fakeRelayServer.openSocket);
    },
    () => Promise.resolve(),
  );
  relayConnection.start();
  await expect.poll(() => relayConnection.state).toBe("offline");

  // Exercise
  relayConnection.connectNow();

  // Verify
  // Well before the second attempt's wait of a second would end.
  await expect
    .poll(() => relayConnection.state, { timeout: 500 })
    .toBe("connected");
});
