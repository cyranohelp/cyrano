// Makes the demos' sounds in `public/assets/demo/sounds/`: the click of a
// mouse button, which it synthesizes, and the desktop app's ringtone,
// from `assets/sounds/`, encoded smaller. It needs `ffmpeg`, and writes the
// same files at every run.
//
// Run as `pnpm --filter @cyrano/site demo-sounds`.
import { mkdir, writeFile } from "node:fs/promises";
import runFfmpeg from "./runFfmpeg.ts";

const SAMPLE_RATE = 48_000;
/**
 * The loudest sample, as a share of full scale: a click is short, and needs to
 * peak high to be heard beside the voices.
 */
const PEAK = 0.95;
const CLICK_DURATION = 0.12;
/** From the button's press to its release, in seconds. */
const RELEASE_DELAY = 0.078;

/** A resonance of the button: its frequency, loudness and decay time. */
interface Resonance {
  hertz: number;
  loudness: number;
  decay: number;
}

const PRESS_RESONANCES: Resonance[] = [
  { hertz: 4600, loudness: 1, decay: 0.0005 },
  { hertz: 2400, loudness: 0.5, decay: 0.001 },
];

/**
 * Even noise in [-1, 1], from a fixed seed, so that every run writes the same
 * file.
 */
function seededNoise(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state * 1_664_525 + 1_013_904_223) % 2 ** 32;
    return (state / 2 ** 32) * 2 - 1;
  };
}

const noise = seededNoise(7);

/**
 * One tick of the button's plastic, starting at `start` seconds: its resonances
 * and a burst of noise, gone within a millisecond or two.
 */
function tick(
  time: number,
  start: number,
  loudness: number,
  resonances: Resonance[],
): number {
  const elapsed = time - start;
  if (elapsed < 0) {
    return 0;
  }
  const resonating = resonances.reduce(
    (sum, resonance) =>
      sum +
      resonance.loudness *
        Math.exp(-elapsed / resonance.decay) *
        Math.sin(2 * Math.PI * resonance.hertz * elapsed),
    0,
  );
  return loudness * (resonating + 0.6 * noise() * Math.exp(-elapsed / 0.0006));
}

/** The click: the press, then the release, softer and a little higher. */
function clickSamples(): number[] {
  const releaseResonances = PRESS_RESONANCES.map((resonance) => ({
    ...resonance,
    hertz: resonance.hertz * 1.15,
  }));
  let previousSample = 0;
  return Array.from(
    { length: Math.round(CLICK_DURATION * SAMPLE_RATE) },
    (_, index) => {
      const time = index / SAMPLE_RATE;
      const sample =
        tick(time, 0.002, 1, PRESS_RESONANCES) +
        tick(time, RELEASE_DELAY, 0.5, releaseResonances);
      // A gentle high-pass: a click has no body.
      const highPassedSample = sample - 0.6 * previousSample;
      previousSample = sample;
      return highPassedSample;
    },
  );
}

/** `samples` as a mono 16-bit WAV file, their loudest at `PEAK`. */
function wavFile(samples: number[]): Buffer {
  const loudest = Math.max(...samples.map((sample) => Math.abs(sample)));
  const pcm = Buffer.alloc(samples.length * 2);
  samples.forEach((sample, index) =>
    pcm.writeInt16LE(Math.round((sample / loudest) * PEAK * 32_767), index * 2),
  );
  const header = Buffer.alloc(44);
  header.write("RIFF", 0);
  header.writeUInt32LE(36 + pcm.length, 4);
  header.write("WAVEfmt ", 8);
  header.writeUInt32LE(16, 16);
  header.writeUInt16LE(1, 20);
  header.writeUInt16LE(1, 22);
  header.writeUInt32LE(SAMPLE_RATE, 24);
  header.writeUInt32LE(SAMPLE_RATE * 2, 28);
  header.writeUInt16LE(2, 32);
  header.writeUInt16LE(16, 34);
  header.write("data", 36);
  header.writeUInt32LE(pcm.length, 40);
  return Buffer.concat([header, pcm]);
}

const soundsUrl = new URL("../public/assets/demo/sounds/", import.meta.url);
await mkdir(soundsUrl, { recursive: true });
await writeFile(new URL("click.wav", soundsUrl), wavFile(clickSamples()));
await runFfmpeg([
  "-i",
  new URL("../../../assets/sounds/ringtone.wav", import.meta.url).pathname,
  ...["-codec:a", "libmp3lame", "-b:a", "64k"],
  new URL("ringtone.mp3", soundsUrl).pathname,
]);
