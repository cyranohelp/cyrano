/**
 * Asks the browser for the helper's microphone, cleaned up for speech. It fails
 * as `getUserMedia` does, with a `DOMException` named after the reason.
 */
export default function openMicrophone(): Promise<MediaStream> {
  // Browsers give no media devices outside a secure context, and some
  // embedded browsers none at all: that is a device without a microphone.
  if (navigator.mediaDevices === undefined) {
    return Promise.reject(
      new DOMException("The browser has no media devices.", "NotFoundError"),
    );
  }
  return navigator.mediaDevices.getUserMedia({
    audio: {
      echoCancellation: true,
      noiseSuppression: true,
      autoGainControl: true,
    },
  });
}
