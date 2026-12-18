import { newHelperCallId } from "../generated/support-wasm/cyrano_support_wasm.js";
import type RoomContent from "../room/RoomContent.ts";
import type HelperCallSignaling from "./HelperCallSignaling.ts";
import type HelperCallState from "./HelperCallState.ts";

/**
 * How long the desktop app has to say that the helper call rings, or that it
 * does not, after the `call`: it replies at once, so a longer silence means
 * that it is not running, or not online.
 */
const REACHING_TIMEOUT_MILLISECONDS = 10_000;

/**
 * How long the helper call may ring: the desktop app rings for a minute, then
 * says that nobody answered; past this the support app no longer waits for it
 * to say so.
 */
const RINGING_TIMEOUT_MILLISECONDS = 75_000;

interface Options {
  signaling: HelperCallSignaling;
  /**
   * The helper's microphone, which the helper call hands over to the remote
   * support session that answers it, and stops when it ends without one; null
   * when the helper calls without one.
   */
  microphone: MediaStream | null;
  /**
   * Called once the user answers, with the remote support session that this
   * device then joins at once, and the microphone to join it with.
   */
  onAnswer: (
    remoteSupportSessionId: string,
    microphone: MediaStream | null,
  ) => void;
}

/**
 * The support app's side of a helper call, as `docs/support-protocol.md`
 * specifies it: it sends the `call` once, then follows the desktop app's
 * replies about it, until the user answers it with a remote support session,
 * declines it, or lets it ring out, or the helper hangs up.
 */
export default class HelperCall {
  state: HelperCallState = { phase: "reaching" };
  /** Drawn for this helper call: the desktop app's replies about it name it. */
  helperCallId = newHelperCallId();
  #options: Options;
  #timeout: ReturnType<typeof setTimeout> | null = null;
  #stopSignaling: () => void = () => undefined;
  #listeners = new Set<() => void>();

  constructor(options: Options) {
    this.#options = options;
  }

  /** For `useSyncExternalStore`: calls `listener` at each new state. */
  subscribe = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => this.#listeners.delete(listener);
  };

  async start(): Promise<void> {
    const { signaling } = this.#options;
    this.#stopSignaling = signaling.onContent((content) =>
      this.#receive(content),
    );
    this.#wait(REACHING_TIMEOUT_MILLISECONDS, "unreachable");
    try {
      await signaling.send({
        type: "call",
        helperCallId: this.helperCallId,
        sentAt: Date.now(),
      });
    } catch (error) {
      console.warn("The helper call is not sent.", error);
      this.#finish("unreachable");
    }
  }

  hangUp(): void {
    if (!this.#active()) {
      return;
    }
    this.#options.signaling
      .send({ type: "hangUp", helperCallId: this.helperCallId })
      .catch((error: unknown) => {
        console.warn("The hang-up is not sent.", error);
      });
    this.#finish("hungUp");
  }

  #receive(content: RoomContent): void {
    if (
      !this.#active() ||
      // A remote support session's signaling names no helper call, but an
      // `open` that answers one.
      !("helperCallId" in content) ||
      // Another device's helper call, or one that this device no longer waits
      // for.
      content.helperCallId !== this.helperCallId
    ) {
      return;
    }
    switch (content.type) {
      case "ringing":
        if (this.state.phase === "reaching") {
          this.#wait(RINGING_TIMEOUT_MILLISECONDS, "notAnswered");
          this.#setState({ phase: "ringing" });
        }
        return;
      case "busy":
      case "declined":
      case "notAnswered":
        this.#finish(content.type);
        return;
      case "open":
        this.#finish("answered");
        this.#options.onAnswer(
          content.remoteSupportSessionId,
          this.#options.microphone,
        );
        return;
      // The support app's own.
      case "call":
      case "hangUp":
        return;
    }
  }

  /**
   * Ends the helper call with `phase` unless something else comes within
   * `timeout`.
   */
  #wait(timeout: number, phase: HelperCallState["phase"]): void {
    this.#clearTimeout();
    this.#timeout = setTimeout(() => this.#finish(phase), timeout);
  }

  #finish(phase: HelperCallState["phase"]): void {
    if (!this.#active()) {
      return;
    }
    this.#clearTimeout();
    this.#stopSignaling();
    // The remote support session that answers the helper call takes the
    // microphone over, and stops it when it ends.
    if (phase !== "answered") {
      for (const track of this.#options.microphone?.getTracks() ?? []) {
        track.stop();
      }
    }
    this.#setState({ phase });
  }

  #active(): boolean {
    return this.state.phase === "reaching" || this.state.phase === "ringing";
  }

  #clearTimeout(): void {
    if (this.#timeout !== null) {
      clearTimeout(this.#timeout);
      this.#timeout = null;
    }
  }

  #setState(state: HelperCallState): void {
    this.state = state;
    for (const listener of this.#listeners) {
      listener();
    }
  }
}
