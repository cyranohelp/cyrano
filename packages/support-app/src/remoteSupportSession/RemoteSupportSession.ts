import type RoomContent from "../room/RoomContent.ts";
import gatheringComplete from "./gatheringComplete.ts";
import parseMicrophoneMessage from "./parseMicrophoneMessage.ts";
import type PointerRect from "./PointerRect.ts";
import type RemoteSupportSessionOptions from "./RemoteSupportSessionOptions.ts";
import type RemoteSupportSessionState from "./RemoteSupportSessionState.ts";

/** The STUN servers of `docs/support-protocol.md`; there is no TURN yet. */
const ICE_SERVERS: RTCIceServer[] = [
  { urls: ["stun:stun.l.google.com:19302", "stun:stun.cloudflare.com:3478"] },
];

/**
 * How long to wait for the desktop app's offer after `ready`, as
 * `docs/support-protocol.md` says: the desktop app offers at once, so a longer
 * wait means that the remote support session will not start.
 */
const OFFER_TIMEOUT_MILLISECONDS = 30_000;

/**
 * The support app's side of a remote support session, as
 * `docs/support-protocol.md` specifies it: it says it is ready, answers the
 * desktop app's offer with every candidate gathered, receives the screen and
 * the voice, sends the microphone, and sends the helper's pointer on the
 * desktop app's `pointer` channel and whether their microphone is on on its
 * `microphone` channel, on which it learns whether the user's is.
 */
export default class RemoteSupportSession {
  state: RemoteSupportSessionState;
  /** The desktop app's screen video and voice, as they arrive. */
  remoteStream = new MediaStream();
  #options: RemoteSupportSessionOptions;
  #peerConnection: RTCPeerConnection | null = null;
  #pointerChannel: RTCDataChannel | null = null;
  #microphoneChannel: RTCDataChannel | null = null;
  #offerTimeout: ReturnType<typeof setTimeout> | null = null;
  #stopSignaling: () => void = () => undefined;
  #listeners = new Set<() => void>();

  constructor(options: RemoteSupportSessionOptions) {
    this.#options = options;
    this.state = {
      phase: "connecting",
      connectedAt: null,
      pointer: null,
      hasMicrophone: options.microphone !== null,
      microphoneOn: options.microphone !== null,
      userMicrophoneOn: true,
    };
  }

  /** For `useSyncExternalStore`: calls `listener` at each new state. */
  subscribe = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => this.#listeners.delete(listener);
  };

  async start(): Promise<void> {
    const { remoteSupportSessionId, signaling } = this.#options;
    this.#stopSignaling = signaling.onContent((content) =>
      this.#receive(content),
    );
    this.#offerTimeout = setTimeout(
      () => this.#finish("notStarted"),
      OFFER_TIMEOUT_MILLISECONDS,
    );
    try {
      await signaling.send({ type: "ready", remoteSupportSessionId });
    } catch (error) {
      console.warn("The ready is not sent.", error);
      this.#finish("notStarted");
    }
  }

  /** Points at a rectangle of the video, or nowhere with null. */
  pointAt(pointer: PointerRect | null): void {
    if (this.#pointerChannel?.readyState === "open") {
      this.#pointerChannel.send(JSON.stringify(pointer));
    }
    this.#setState({ ...this.state, pointer });
  }

  setMicrophoneOn(microphoneOn: boolean): void {
    for (const track of this.#options.microphone?.getAudioTracks() ?? []) {
      track.enabled = microphoneOn;
    }
    if (this.#microphoneChannel?.readyState === "open") {
      this.#microphoneChannel.send(JSON.stringify({ on: microphoneOn }));
    }
    this.#setState({ ...this.state, microphoneOn });
  }

  end(): void {
    const { remoteSupportSessionId, signaling } = this.#options;
    signaling
      .send({ type: "end", remoteSupportSessionId })
      .catch((error: unknown) => {
        console.warn(
          "The end of the remote support session is not sent.",
          error,
        );
      });
    this.#finish("endedByHelper");
  }

  #receive(content: RoomContent): void {
    if (
      !this.#active() ||
      // A helper call's contents name no remote support session.
      !("remoteSupportSessionId" in content) ||
      content.remoteSupportSessionId !== this.#options.remoteSupportSessionId
    ) {
      return;
    }
    if (content.type === "offer" && this.#peerConnection === null) {
      this.#answer(content.sdp).catch((error: unknown) => {
        console.warn("The offer is not answered.", error);
        this.#finish("notConnected");
      });
    } else if (content.type === "end") {
      this.#finish("endedByUser");
    }
  }

  async #answer(sdp: string): Promise<void> {
    this.#clearOfferTimeout();
    const { remoteSupportSessionId, signaling, microphone, iceServers } =
      this.#options;
    const peerConnection = new RTCPeerConnection({
      iceServers: iceServers ?? ICE_SERVERS,
    });
    this.#peerConnection = peerConnection;
    peerConnection.addEventListener("track", (event) => {
      this.remoteStream.addTrack(event.track);
      this.#setState({ ...this.state });
    });
    peerConnection.addEventListener("datachannel", (event) => {
      if (event.channel.label === "pointer") {
        const pointerChannel = event.channel;
        this.#pointerChannel = pointerChannel;
        // The helper may point before the channel opens.
        pointerChannel.addEventListener("open", () => {
          if (this.state.pointer !== null) {
            pointerChannel.send(JSON.stringify(this.state.pointer));
          }
        });
      } else if (event.channel.label === "microphone") {
        const microphoneChannel = event.channel;
        this.#microphoneChannel = microphoneChannel;
        // The desktop app learns the microphone's state as the channel
        // opens: the helper may have turned it off before.
        microphoneChannel.addEventListener("open", () =>
          microphoneChannel.send(
            JSON.stringify({ on: this.state.microphoneOn }),
          ),
        );
        microphoneChannel.addEventListener("message", (event: MessageEvent) => {
          const microphoneMessage = parseMicrophoneMessage(event.data);
          if (microphoneMessage !== null) {
            this.#setState({
              ...this.state,
              userMicrophoneOn: microphoneMessage.on,
            });
          }
        });
      }
    });
    peerConnection.addEventListener("connectionstatechange", () => {
      const { connectionState } = peerConnection;
      if (connectionState === "connected" && this.state.connectedAt === null) {
        this.#setState({
          ...this.state,
          phase: "connected",
          connectedAt: Date.now(),
        });
      } else if (connectionState === "failed") {
        this.#finish(
          this.state.connectedAt === null ? "notConnected" : "connectionLost",
        );
      }
    });
    await peerConnection.setRemoteDescription({ type: "offer", sdp });
    // Without a microphone the answer only receives audio: the desktop app
    // still sends the user's voice.
    if (microphone !== null) {
      for (const track of microphone.getAudioTracks()) {
        peerConnection.addTrack(track, microphone);
      }
    }
    await peerConnection.setLocalDescription(
      await peerConnection.createAnswer(),
    );
    await gatheringComplete(peerConnection);
    await signaling.send({
      type: "answer",
      remoteSupportSessionId,
      // Set just above, with every candidate gathered.
      sdp: peerConnection.localDescription!.sdp,
    });
  }

  #finish(phase: RemoteSupportSessionState["phase"]): void {
    if (!this.#active()) {
      return;
    }
    this.#clearOfferTimeout();
    this.#stopSignaling();
    this.#peerConnection?.close();
    for (const track of this.#options.microphone?.getTracks() ?? []) {
      track.stop();
    }
    this.#setState({ ...this.state, phase, pointer: null });
  }

  #active(): boolean {
    return (
      this.state.phase === "connecting" || this.state.phase === "connected"
    );
  }

  #clearOfferTimeout(): void {
    if (this.#offerTimeout !== null) {
      clearTimeout(this.#offerTimeout);
      this.#offerTimeout = null;
    }
  }

  #setState(state: RemoteSupportSessionState): void {
    this.state = state;
    for (const listener of this.#listeners) {
      listener();
    }
  }
}
