/**
 * A tone in place of the helper's microphone: headless Chromium's
 * `getUserMedia` never resolves on macOS, even with a fake device.
 */
export default function toneMicrophone(): MediaStream {
  const audioContext = new AudioContext();
  const oscillator = audioContext.createOscillator();
  const destination = audioContext.createMediaStreamDestination();
  oscillator.connect(destination);
  oscillator.start();
  return destination.stream;
}
