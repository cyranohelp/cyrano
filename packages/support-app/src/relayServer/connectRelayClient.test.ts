import { expect, it } from "vitest";
import connectRelayClient from "./connectRelayClient.ts";
import type RelaySocket from "./RelaySocket.ts";

it("rejects when the connection closes before it opens", async () => {
  // Setup mocks
  const openSocket = (): RelaySocket => {
    const closeListeners: ((event: MessageEvent<unknown>) => void)[] = [];
    setTimeout(() => {
      for (const listener of closeListeners) {
        listener(new MessageEvent("close"));
      }
    });
    return {
      addEventListener: (
        type: string,
        listener: (event: MessageEvent<unknown>) => void,
      ) => {
        if (type === "close") {
          closeListeners.push(listener);
        }
      },
      send: () => undefined,
      close: () => undefined,
    };
  };

  // Exercise
  const connection = connectRelayClient("ws://relay.test", openSocket);

  // Verify
  await expect(connection).rejects.toThrow("connectionClosed");
});

it("resolves with the client once the connection opens", async () => {
  // Setup mocks
  const openListeners: ((event: MessageEvent<unknown>) => void)[] = [];
  const openSocket = (): RelaySocket => ({
    addEventListener: (
      type: string,
      listener: (event: MessageEvent<unknown>) => void,
    ) => {
      if (type === "open") {
        openListeners.push(listener);
      }
    },
    send: () => undefined,
    close: () => undefined,
  });

  // Exercise
  const connection = connectRelayClient("ws://relay.test", openSocket);
  for (const listener of openListeners) {
    listener(new MessageEvent("open"));
  }

  // Verify
  await expect(connection).resolves.toBeDefined();
});
