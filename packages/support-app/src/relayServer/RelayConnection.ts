import type RelayClient from "./RelayClient.ts";

/** Whether the app reaches the relay server. */
type ConnectionState = "connecting" | "connected" | "offline";

/** The waits between attempts to connect again, the last one repeated. */
const RETRY_DELAYS_MILLISECONDS = [1_000, 2_000, 5_000, 10_000, 30_000];

/**
 * Keeps a connection to the relay server open while the app needs one: it
 * connects, prepares each new connection with `onConnected`, such as joining
 * the room again, connects again at once whenever an established one closes,
 * and, after a wait, whenever an attempt fails.
 */
export default class RelayConnection {
  state: ConnectionState = "connecting";
  #connect: () => Promise<RelayClient>;
  #onConnected: (relayClient: RelayClient) => Promise<void>;
  #relayClient: RelayClient | null = null;
  #stateListeners = new Set<() => void>();
  #stopped = false;
  /** Ends the wait before the next attempt, while there is one. */
  #endRetryWait: (() => void) | null = null;

  constructor(
    connect: () => Promise<RelayClient>,
    onConnected: (relayClient: RelayClient) => Promise<void>,
  ) {
    this.#connect = connect;
    this.#onConnected = onConnected;
  }

  start(): void {
    void this.#run();
  }

  /** The open connection, or null while there is none. */
  get openRelayClient(): RelayClient | null {
    return this.#relayClient;
  }

  onStateChange(listener: () => void): () => void {
    this.#stateListeners.add(listener);
    return () => this.#stateListeners.delete(listener);
  }

  /**
   * Tries to connect at once if it waits to try again, as when the network
   * comes back: the waits grow to 30 seconds.
   */
  connectNow(): void {
    this.#endRetryWait?.();
  }

  stop(): void {
    this.#stopped = true;
    this.#endRetryWait?.();
    this.#relayClient?.close();
  }

  async #run(): Promise<void> {
    let failedAttempts = 0;
    while (!this.#stopped) {
      const established = await this.#holdConnection();
      if (this.#stopped) {
        return;
      }
      if (established) {
        // API Gateway closes a connection that stays idle for 10 minutes:
        // connecting again at once keeps the gap, in which room messages are
        // lost, as short as it can be, and shows nothing that went wrong.
        failedAttempts = 0;
        this.#setState("connecting");
        continue;
      }
      this.#setState("offline");
      const delay =
        RETRY_DELAYS_MILLISECONDS[
          Math.min(failedAttempts, RETRY_DELAYS_MILLISECONDS.length - 1)
        ];
      failedAttempts += 1;
      await new Promise<void>((resolve) => {
        const retryTimeout = setTimeout(resolve, delay);
        this.#endRetryWait = () => {
          clearTimeout(retryTimeout);
          resolve();
        };
      });
      this.#endRetryWait = null;
    }
  }

  /**
   * Connects, prepares the connection and holds it until it closes, and
   * resolves with whether it was established.
   */
  async #holdConnection(): Promise<boolean> {
    try {
      const relayClient = await this.#connect();
      const closed = new Promise<void>((resolve) =>
        relayClient.onClose(resolve),
      );
      if (this.#stopped) {
        relayClient.close();
        return false;
      }
      try {
        await this.#onConnected(relayClient);
      } catch (error) {
        relayClient.close();
        throw error;
      }
      // `stop` closes only the open connection, which this one is not yet.
      if (this.#stopped) {
        relayClient.close();
        return false;
      }
      this.#relayClient = relayClient;
      this.#setState("connected");
      await closed;
      this.#relayClient = null;
      return true;
    } catch (error) {
      console.warn("The relay server is out of reach.", error);
      return false;
    }
  }

  #setState(state: ConnectionState): void {
    this.state = state;
    for (const listener of this.#stateListeners) {
      listener();
    }
  }
}
