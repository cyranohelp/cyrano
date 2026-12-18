import type RelaySocket from "../relayServer/RelaySocket.ts";
import FakeNameplates from "./FakeNameplates.ts";

type Request = Record<string, unknown> & { type: string; requestId: number };

interface FakeConnection {
  /** The join token of the room it joined, or null. */
  joinToken: string | null;
  deliver: (message: Record<string, unknown>) => void;
  /** Closes it from the server's side. */
  drop: () => void;
}

/**
 * A relay server in memory, for the tests: it keeps rooms and nameplates as
 * `docs/support-protocol.md` specifies. `openSocket` connects a client to it;
 * the other methods play the desktop app's side.
 */
export default class FakeRelayServer {
  /** The answer to the next request, in place of its own. */
  answerNextRequestWith: Record<string, unknown> | null = null;
  /** Whether it answers requests at all; a connection that died does not. */
  answering = true;
  /** Every request that a client sent, in order. */
  requests: Request[] = [];
  #connections = new Set<FakeConnection>();
  #nameplates = new FakeNameplates();

  openSocket = (_url: string): RelaySocket => {
    const listeners = new Map<
      string,
      ((event: MessageEvent<unknown>) => void)[]
    >();
    const dispatch = (type: string, data?: unknown) => {
      for (const listener of listeners.get(type) ?? []) {
        listener(new MessageEvent(type, { data }));
      }
    };
    const connection: FakeConnection = {
      joinToken: null,
      deliver: (message) =>
        setTimeout(() => dispatch("message", JSON.stringify(message))),
      drop: () => {
        this.#disconnect(connection);
        setTimeout(() => dispatch("close"));
      },
    };
    this.#connections.add(connection);
    setTimeout(() => dispatch("open"));
    return {
      addEventListener: (
        type: string,
        listener: (event: MessageEvent<unknown>) => void,
      ) => listeners.set(type, [...(listeners.get(type) ?? []), listener]),
      send: (data: string) => {
        const request = JSON.parse(data) as Request;
        this.requests.push(request);
        this.#handle(connection, request);
      },
      close: connection.drop,
    };
  };

  /** Closes every client's connection, as a server that restarts does. */
  dropConnections(): void {
    for (const connection of this.#connections) {
      connection.drop();
    }
  }

  /**
   * Joins the room of `joinToken` as the desktop app does, with `onMessage`
   * called with each room message that a client sends, and returns the function
   * that sends the desktop app's.
   */
  joinRoomAsDesktopApp(
    joinToken: string,
    onMessage: (message: string) => void,
  ): (message: string) => void {
    const desktopApp: FakeConnection = {
      joinToken,
      deliver: (message) => {
        if (message["type"] === "message") {
          setTimeout(() => onMessage(String(message["message"])));
        }
      },
      drop: () => this.#disconnect(desktopApp),
    };
    this.#connections.add(desktopApp);
    return (message) => this.#passOn(desktopApp, message);
  }

  /**
   * Opens a nameplate as the desktop app does, with `onPayload` called with
   * each of the support app's payloads, and returns it with the functions that
   * send the desktop app's payloads and close it.
   */
  openNameplateAsDesktopApp(onPayload: (payload: string) => void): {
    nameplate: string;
    send: (payload: string) => void;
    close: () => void;
  } {
    const desktopApp = {
      deliver: (message: Record<string, unknown>) => {
        if (message["type"] === "nameplatePayload") {
          setTimeout(() => onPayload(String(message["payload"])));
        }
      },
    };
    const nameplate = this.#nameplates.open(desktopApp);
    return {
      nameplate,
      send: (payload) => this.#nameplates.send(nameplate, desktopApp, payload),
      close: () => this.#nameplates.close(nameplate, desktopApp),
    };
  }

  #passOn(sender: FakeConnection, message: string): void {
    for (const connection of this.#connections) {
      if (connection !== sender && connection.joinToken === sender.joinToken) {
        connection.deliver({ type: "message", message });
      }
    }
  }

  #disconnect(connection: FakeConnection): void {
    this.#connections.delete(connection);
    this.#nameplates.leave(connection);
  }

  #handle(connection: FakeConnection, request: Request): void {
    const answer = (fields: Record<string, unknown>) =>
      connection.deliver({ ...fields, requestId: request.requestId });
    if (!this.answering) {
      return;
    }
    if (this.answerNextRequestWith !== null) {
      answer(this.answerNextRequestWith);
      this.answerNextRequestWith = null;
      return;
    }
    switch (request.type) {
      case "joinRoom":
        connection.joinToken = String(request["joinToken"]);
        answer({ type: "roomJoined" });
        return;
      case "send":
        if (connection.joinToken === null) {
          answer({ type: "error", code: "notInRoom", message: "join first" });
          return;
        }
        this.#passOn(connection, String(request["message"]));
        answer({ type: "sent" });
        return;
      case "joinNameplate": {
        const nameplate = String(request["nameplate"]);
        const joined = this.#nameplates.join(nameplate, connection);
        answer({ type: joined ? "nameplateJoined" : "unknownNameplate" });
        return;
      }
      case "sendNameplate":
        this.#nameplates.send(
          String(request["nameplate"]),
          connection,
          String(request["payload"]),
        );
        answer({ type: "nameplateSent" });
        return;
      case "closeNameplate":
        this.#nameplates.close(String(request["nameplate"]), connection);
        answer({ type: "nameplateClosed", nameplate: request["nameplate"] });
        return;
      default:
        answer({
          type: "error",
          code: "invalidRequest",
          message: request.type,
        });
    }
  }
}
