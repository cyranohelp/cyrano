/**
 * How long ICE may take to gather its candidates, as long as the desktop app
 * waits for its own: a STUN server that does not answer only loses its own
 * candidates.
 */
const GATHERING_TIMEOUT_MILLISECONDS = 10_000;

/**
 * Resolves once `peerConnection` has gathered every ICE candidate, or after 10
 * seconds with those gathered by then.
 */
export default function gatheringComplete(
  peerConnection: RTCPeerConnection,
): Promise<void> {
  return new Promise((resolve) => {
    const finish = () => {
      clearTimeout(gatheringTimeout);
      peerConnection.removeEventListener("icegatheringstatechange", check);
      resolve();
    };
    const check = () => {
      if (peerConnection.iceGatheringState === "complete") {
        finish();
      }
    };
    const gatheringTimeout = setTimeout(finish, GATHERING_TIMEOUT_MILLISECONDS);
    peerConnection.addEventListener("icegatheringstatechange", check);
    check();
  });
}
