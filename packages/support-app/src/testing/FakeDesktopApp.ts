import type { SupportKey } from "../generated/support-wasm/cyrano_support_wasm.js";
import gatheringComplete from "../remoteSupportSession/gatheringComplete.ts";
import type RemoteSupportSessionSignaling from "../remoteSupportSession/RemoteSupportSessionSignaling.ts";
import type RoomContent from "../room/RoomContent.ts";
import type FakeRelayServer from "./FakeRelayServer.ts";
import joinAsDesktopApp from "./joinAsDesktopApp.ts";

/**
 * A user's desktop app in the same page, for the tests of remote support
 * sessions and helper calls: it receives what the support app sends, through
 * `signaling` or, once it joins one, through a room of the fake relay server;
 * it offers a canvas's video and the `pointer` and `microphone` channels to the
 * support app that says it is ready, keeps what arrives on them, and sends on
 * `microphone` what its test says, and answers the helper calls that it
 * receives as its test says.
 */
export default class FakeDesktopApp {
  /** Whether the support app reaches the desktop app to send it anything. */
  connected = true;
  /** Whether it offers at all; one whose connection broke does not. */
  offering = true;
  sentContents: RoomContent[] = [];
  pointerMessages: string[] = [];
  microphoneMessages: string[] = [];
  peerConnection = new RTCPeerConnection();
  #microphoneChannel: RTCDataChannel | null = null;
  #listeners = new Set<(content: RoomContent) => void>();

  signaling: RemoteSupportSessionSignaling = {
    send: (content) => {
      this.sentContents.push(content);
      if (!this.connected) {
        return Promise.reject(new Error("the relay server is out of reach"));
      }
      setTimeout(() => void this.#receive(content));
      return Promise.resolve();
    },
    onContent: (listener) => {
      this.#listeners.add(listener);
      return () => this.#listeners.delete(listener);
    },
  };

  /** Sends `content` to the support app. */
  sendToSupportApp(content: RoomContent): void {
    for (const listener of this.#listeners) {
      listener(content);
    }
  }

  /** The ID of the latest helper call that the support app made. */
  get helperCallId(): string {
    const helperCall = this.sentContents.findLast(
      (content) => content.type === "call",
    );
    if (helperCall === undefined) {
      throw new Error("The support app made no helper call.");
    }
    return helperCall.helperCallId;
  }

  /**
   * Says `type` about the support app's latest helper call, as the desktop app
   * does when it rings, when the user is busy or declines it, and when it rang
   * without an answer.
   */
  sendAboutHelperCall(
    type: "ringing" | "busy" | "declined" | "notAnswered",
  ): void {
    this.sendToSupportApp({ type, helperCallId: this.helperCallId });
  }

  /**
   * Sends `text` to the support app on the `microphone` channel, which must be
   * open: as it is once the support app has sent its state on it.
   */
  sendOnMicrophoneChannel(text: string): void {
    this.#microphoneChannel?.send(text);
  }

  /**
   * Joins the room of `supportKey` on `fakeRelayServer`, through which it
   * receives and sends from then on, sealing and opening as the desktop app.
   */
  joinRoom(fakeRelayServer: FakeRelayServer, supportKey: SupportKey): void {
    const sendToSupportApp = joinAsDesktopApp(
      fakeRelayServer,
      supportKey,
      (content) => {
        this.sentContents.push(content);
        void this.#receive(content);
      },
    );
    this.#listeners.clear();
    this.#listeners.add(sendToSupportApp);
  }

  async #receive(content: RoomContent): Promise<void> {
    if (content.type === "ready" && this.offering) {
      await this.#offer(content.remoteSupportSessionId);
    } else if (content.type === "answer") {
      await this.peerConnection.setRemoteDescription({
        type: "answer",
        sdp: content.sdp,
      });
    }
  }

  async #offer(remoteSupportSessionId: string): Promise<void> {
    const canvas = document.createElement("canvas");
    canvas.width = 320;
    canvas.height = 200;
    const context = canvas.getContext("2d");
    const screen = canvas.captureStream(10);
    const paint = setInterval(() => {
      context?.fillRect(0, 0, Math.random() * 320, 200);
    }, 100);
    this.peerConnection.addEventListener("connectionstatechange", () => {
      if (this.peerConnection.connectionState === "closed") {
        clearInterval(paint);
      }
    });
    for (const track of screen.getVideoTracks()) {
      this.peerConnection.addTrack(track, screen);
    }
    const pointerChannel = this.peerConnection.createDataChannel("pointer");
    pointerChannel.addEventListener("message", (event: MessageEvent) =>
      this.pointerMessages.push(String(event.data)),
    );
    const microphoneChannel =
      this.peerConnection.createDataChannel("microphone");
    this.#microphoneChannel = microphoneChannel;
    microphoneChannel.addEventListener("message", (event: MessageEvent) =>
      this.microphoneMessages.push(String(event.data)),
    );
    await this.peerConnection.setLocalDescription(
      await this.peerConnection.createOffer(),
    );
    await gatheringComplete(this.peerConnection);
    this.sendToSupportApp({
      type: "offer",
      remoteSupportSessionId,
      sdp: this.peerConnection.localDescription?.sdp ?? "",
    });
  }
}
