/**
 * The part of a browser's `WebSocket` that the relay client uses, so that the
 * tests can connect it to a fake relay server.
 */
interface RelaySocket {
  addEventListener(
    type: "open" | "close" | "error",
    listener: () => void,
  ): void;
  addEventListener(
    type: "message",
    listener: (event: MessageEvent<unknown>) => void,
  ): void;
  send(data: string): void;
  close(): void;
}

export default RelaySocket;
