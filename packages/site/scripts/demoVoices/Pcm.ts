/** Mono signed 16-bit little-endian samples. */
export default interface Pcm {
  samples: Buffer;
  sampleRate: number;
}
