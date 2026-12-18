import parseServerMessage from "./parseServerMessage.ts";
import type PassedMessage from "./PassedMessage.ts";
import RelayFailure from "./RelayFailure.ts";
import type RelaySocket from "./RelaySocket.ts";
import type ServerMessage from "./ServerMessage.ts";

/** The largest WebSocket message that the relay server accepts. */
const MAXIMUM_MESSAGE_BYTES = 32 * 1024;

/**
 * How long the relay server has to answer a request, as the desktop app's relay
 * client waits: a connection that stays silent longer is taken for dead.
 */
const ANSWER_TIMEOUT_MILLISECONDS = 15_000;

type Answer = Exclude<ServerMessage, { type: "message" | "nameplatePayload" }>;
type AnswerOf<Type extends Answer["type"]> = Extract<Answer, { type: Type }>;

/** Answers that refuse a request, whatever it was. */
const refusalTypes = new Set(["rateLimited", "tooLarge", "roomFull"]);

interface PendingRequest {
  resolve: (answer: Answer) => void;
  reject: (error: RelayFailure) => void;
}

/**
 * One open connection to a relay server, which `connectRelayClient` opens:
 * requests that resolve with their answers, and the messages that the server
 * passes on. It never reconnects: once it closes, every pending request
 * rejects, and its owner connects again. It closes itself when a request gets
 * no answer in time.
 */
export default class RelayClient {
  #socket: RelaySocket;
  #nextRequestId = 1;
  #pendingRequests = new Map<number, PendingRequest>();
  #passedMessageListeners = new Set<(message: PassedMessage) => void>();
  #closeListeners = new Set<() => void>();
  #closed = false;

  constructor(socket: RelaySocket) {
    this.#socket = socket;
    socket.addEventListener("message", (event) => {
      if (typeof event.data === "string") {
        this.#receive(event.data);
      }
    });
    socket.addEventListener("close", () =>
      this.#closeWith("the connection closed"),
    );
    socket.addEventListener("error", () =>
      this.#closeWith("the connection failed"),
    );
  }

  /** Joins the room of `joinToken`, in base64url, for the connection's life. */
  async joinRoom(joinToken: string): Promise<void> {
    await this.#request("roomJoined", { type: "joinRoom", joinToken });
  }

  /** Passes a room message, in base64url, to the room's other connections. */
  async send(message: string): Promise<void> {
    await this.#request("sent", { type: "send", message });
  }

  /**
   * Joins the nameplate that another connection opened, and resolves with
   * whether it could: false when no connection has it open.
   */
  async joinNameplate(nameplate: string): Promise<boolean> {
    const answer = await this.#request(
      ["nameplateJoined", "unknownNameplate"],
      {
        type: "joinNameplate",
        nameplate,
      },
    );
    return answer.type === "nameplateJoined";
  }

  async sendNameplate(nameplate: string, payload: string): Promise<void> {
    await this.#request("nameplateSent", {
      type: "sendNameplate",
      nameplate,
      payload,
    });
  }

  async closeNameplate(nameplate: string): Promise<void> {
    await this.#request("nameplateClosed", {
      type: "closeNameplate",
      nameplate,
    });
  }

  /** Calls `listener` with each passed message, until the returned function. */
  onPassedMessage(listener: (message: PassedMessage) => void): () => void {
    this.#passedMessageListeners.add(listener);
    return () => this.#passedMessageListeners.delete(listener);
  }

  /** Calls `listener` once the connection closes, for whatever reason. */
  onClose(listener: () => void): () => void {
    this.#closeListeners.add(listener);
    return () => this.#closeListeners.delete(listener);
  }

  close(): void {
    this.#socket.close();
    this.#closeWith("the client closed the connection");
  }

  #request<Type extends Answer["type"]>(
    expectedTypes: Type | Type[],
    body: Record<string, unknown> & { type: string },
  ): Promise<AnswerOf<Type>> {
    if (this.#closed) {
      return Promise.reject(
        new RelayFailure("connectionClosed", "the connection is closed"),
      );
    }
    const requestId = this.#nextRequestId;
    this.#nextRequestId += 1;
    const text = JSON.stringify({ ...body, requestId });
    // API Gateway refuses a WebSocket frame over 32 KB, and browsers never
    // split a message into frames: the server would only drop the connection.
    if (new TextEncoder().encode(text).length > MAXIMUM_MESSAGE_BYTES) {
      return Promise.reject(
        new RelayFailure(
          "messageTooLarge",
          `${body.type} is over ${MAXIMUM_MESSAGE_BYTES} bytes`,
        ),
      );
    }
    const types: string[] = [expectedTypes].flat();
    return new Promise((resolve, reject) => {
      const answerTimeout = setTimeout(() => {
        this.#socket.close();
        this.#closeWith(`${body.type} got no answer in time`);
      }, ANSWER_TIMEOUT_MILLISECONDS);
      this.#pendingRequests.set(requestId, {
        resolve: (answer) => {
          clearTimeout(answerTimeout);
          if (types.includes(answer.type)) {
            resolve(answer as AnswerOf<Type>);
          } else if (answer.type === "error") {
            reject(new RelayFailure(answer.code, answer.message));
          } else {
            const code = refusalTypes.has(answer.type)
              ? answer.type
              : "unexpectedAnswer";
            reject(
              new RelayFailure(code, `${body.type} answered ${answer.type}`),
            );
          }
        },
        reject: (error) => {
          clearTimeout(answerTimeout);
          reject(error);
        },
      });
      this.#socket.send(text);
    });
  }

  #receive(text: string): void {
    const message = parseServerMessage(text);
    if (message === null) {
      return;
    }
    if (message.type === "message" || message.type === "nameplatePayload") {
      this.#push(message);
    } else if (message.requestId === null) {
      if (message.type === "nameplateClosed") {
        this.#push({ ...message, requestId: null });
      }
    } else {
      const pendingRequest = this.#pendingRequests.get(message.requestId);
      this.#pendingRequests.delete(message.requestId);
      pendingRequest?.resolve(message);
    }
  }

  #push(message: PassedMessage): void {
    for (const listener of this.#passedMessageListeners) {
      listener(message);
    }
  }

  #closeWith(reason: string): void {
    if (this.#closed) {
      return;
    }
    this.#closed = true;
    for (const pendingRequest of this.#pendingRequests.values()) {
      pendingRequest.reject(new RelayFailure("connectionClosed", reason));
    }
    this.#pendingRequests.clear();
    for (const listener of this.#closeListeners) {
      listener();
    }
  }
}
