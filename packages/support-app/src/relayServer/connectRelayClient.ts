import RelayClient from "./RelayClient.ts";
import RelayFailure from "./RelayFailure.ts";
import type RelaySocket from "./RelaySocket.ts";

/** How long the relay server has to accept the connection. */
const CONNECTION_TIMEOUT_MILLISECONDS = 15_000;

/**
 * Connects to the relay server at `url`, a WebSocket URL, and resolves with the
 * client once the connection is open: a browser's WebSocket refuses to send
 * before.
 */
export default function connectRelayClient(
  url: string,
  openSocket: (url: string) => RelaySocket = (socketUrl) =>
    new WebSocket(socketUrl),
): Promise<RelayClient> {
  const socket = openSocket(url);
  const relayClient = new RelayClient(socket);
  return new Promise((resolve, reject) => {
    const timeout = setTimeout(() => {
      relayClient.close();
      reject(new RelayFailure("connectionClosed", "not open in time"));
    }, CONNECTION_TIMEOUT_MILLISECONDS);
    const stopWatchingClose = relayClient.onClose(() => {
      clearTimeout(timeout);
      reject(new RelayFailure("connectionClosed", "closed before it opened"));
    });
    socket.addEventListener("open", () => {
      clearTimeout(timeout);
      stopWatchingClose();
      resolve(relayClient);
    });
  });
}
