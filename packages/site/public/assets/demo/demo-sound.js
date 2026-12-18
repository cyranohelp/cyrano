// The demos' sound: what the user, Cyrano and the helper say, in the page's
// language, made by `scripts/demoVoices/`, the mouse's click and the desktop
// app's ringtone, made by `scripts/makeDemoSounds.ts`. It plays with the Web Audio API, which a
// browser lets a page play only once the visitor has acted on it: `turnOn`
// must run in the handler of a click. Until then the demos are silent. The
// sound buttons, under each demo's screen, show whether it is on, and turn it
// on and off. While the sound is on, a phase in which someone speaks lasts
// until they have finished, and a beat more, and the request is written out
// as the user says it.

import DEMO_PHASES from "./demo-phases.js";

const CLICK_URL = "/assets/demo/sounds/click.wav";
// From the first character of the request written out to the last, in
// milliseconds: `WRITING_TIME` in `src/components/writtenOutCharacters.ts`.
const WRITING_TIME = 1800;
// After someone has spoken, before the phase moves on.
const BEAT_AFTER_SPEECH = 400;

export default class DemoSound {
  /** Created on the first turn on, in a click's handler. */
  #audioContext;
  #isOn = false;
  /** Whether the demo is paused, which holds its sound where it is. */
  #isPaused = false;
  /** Each clip's URL, and its sound, once loaded and decoded. */
  #loadingClips = new Map();
  /** The clips fetched before the sound is turned on, still to decode. */
  #fetchingClips = new Map();
  #audioBuffers = new Map();
  #playingSources = new Set();
  /**
   * The hero's scene, which holds the demos and the speech bubble, both of
   * which write the request out, and the URL of the folder of the page's
   * language's voices.
   */
  #heroScene;
  #soundButtons;
  /**
   * Every clip the demos play, which turning on loads, so that each is ready
   * when its demo plays it.
   */
  #clipUrls;

  constructor(heroScene, soundButtons, demos) {
    this.#heroScene = heroScene;
    this.#soundButtons = soundButtons;
    const allDemoPhases = demos.flatMap((demo) =>
      DEMO_PHASES[demo.dataset.demo].map((demoPhase) => ({ demo, demoPhase })),
    );
    const soundUrls = [
      CLICK_URL,
      ...allDemoPhases.flatMap(({ demoPhase }) =>
        demoPhase.soundEffect ? [soundEffectUrlOf(demoPhase.soundEffect)] : [],
      ),
    ];
    this.#clipUrls = [
      ...soundUrls,
      ...allDemoPhases.flatMap(({ demo, demoPhase }) =>
        demoPhase.clip ? [this.#demoClipUrl(demo, demoPhase.clip)] : [],
      ),
    ];
    // The click and the sound effects, small, are fetched at once, so that
    // they are ready as soon as the sound is turned on: the ringtone plays a
    // moment after the click that plays its demo, sooner than the voices.
    for (const soundUrl of soundUrls) {
      const fetchingClip = fetchClip(soundUrl);
      // A failure waits for `#load`, which handles it, or for nothing if the
      // sound is never turned on: it is not an unhandled rejection.
      fetchingClip.catch(() => {});
      this.#fetchingClips.set(soundUrl, fetchingClip);
    }
  }

  get isOn() {
    return this.#isOn;
  }

  turnOn() {
    if (this.#audioContext === undefined) {
      this.#audioContext = new AudioContext();
    }
    if (!this.#isPaused) {
      this.#audioContext.resume();
    }
    for (const clipUrl of this.#clipUrls) {
      this.#load(clipUrl);
    }
    this.#setIsOn(true);
  }

  turnOff() {
    this.stop();
    this.#setIsOn(false);
  }

  /**
   * Plays the phase's clip, its sound effect and its clicks, while the sound is
   * on, and paces the request's writing out to the user's voice. How long the
   * phase lasts: as long as its clip, and a beat more, if that is longer than
   * its duration.
   */
  playPhase(demo, demoPhase) {
    const clipUrl = demoPhase.clip
      ? this.#demoClipUrl(demo, demoPhase.clip)
      : undefined;
    const clipDuration = clipUrl ? this.#duration(clipUrl) : undefined;
    if (demoPhase.clip === "request") {
      this.#heroScene.style.setProperty(
        "--writing-pace",
        String((clipDuration ?? WRITING_TIME) / WRITING_TIME),
      );
    }
    for (const clickDelay of demoPhase.clicks ?? []) {
      this.#play(CLICK_URL, clickDelay);
    }
    let phaseDuration = demoPhase.duration;
    const soundEffectUrl = demoPhase.soundEffect
      ? soundEffectUrlOf(demoPhase.soundEffect)
      : undefined;
    const soundEffectDuration = soundEffectUrl
      ? this.#duration(soundEffectUrl)
      : undefined;
    if (soundEffectDuration !== undefined) {
      this.#play(soundEffectUrl, 0);
      phaseDuration = Math.max(
        phaseDuration,
        soundEffectDuration + BEAT_AFTER_SPEECH,
      );
    }
    if (clipDuration !== undefined) {
      const clipDelay = demoPhase.clipDelay ?? 0;
      this.#play(clipUrl, clipDelay);
      phaseDuration = Math.max(
        phaseDuration,
        clipDelay + clipDuration + BEAT_AFTER_SPEECH,
      );
    }
    return phaseDuration;
  }

  #demoClipUrl(demo, clip) {
    return `${this.#heroScene.dataset.voices}${demo.dataset.demo}/${clip}.mp3`;
  }

  /**
   * How long the clip at `clipUrl` lasts, in milliseconds, while the sound is
   * on and the clip loaded: else undefined, and `#play` would play nothing.
   */
  #duration(clipUrl) {
    const audioBuffer = this.#audioBuffers.get(clipUrl);
    return this.#isOn && audioBuffer ? audioBuffer.duration * 1000 : undefined;
  }

  /** Plays the clip at `clipUrl` after `delay` milliseconds, if it can. */
  #play(clipUrl, delay) {
    const audioBuffer = this.#audioBuffers.get(clipUrl);
    if (!this.#isOn || !audioBuffer) {
      return;
    }
    const source = this.#audioContext.createBufferSource();
    source.buffer = audioBuffer;
    source.connect(this.#audioContext.destination);
    source.addEventListener("ended", () => this.#playingSources.delete(source));
    this.#playingSources.add(source);
    // On the audio's clock, which a pause holds.
    source.start(this.#audioContext.currentTime + delay / 1000);
  }

  /** Holds every clip playing or about to where it is, until `resume`. */
  pause() {
    this.#isPaused = true;
    this.#audioContext?.suspend();
  }

  resume() {
    this.#isPaused = false;
    if (this.#isOn) {
      this.#audioContext.resume();
    }
  }

  /** Silences every clip playing, paused or not. */
  stop() {
    for (const source of this.#playingSources) {
      source.stop();
    }
    this.#playingSources.clear();
  }

  #setIsOn(isOn) {
    this.#isOn = isOn;
    for (const soundButton of this.#soundButtons) {
      soundButton.setAttribute("aria-pressed", String(isOn));
    }
  }

  #load(clipUrl) {
    if (this.#loadingClips.has(clipUrl)) {
      return;
    }
    const fetchingClip = this.#fetchingClips.get(clipUrl) ?? fetchClip(clipUrl);
    this.#fetchingClips.delete(clipUrl);
    const loadingClip = fetchingClip
      .then((arrayBuffer) => this.#audioContext.decodeAudioData(arrayBuffer))
      .then((audioBuffer) => this.#audioBuffers.set(clipUrl, audioBuffer))
      // A clip that fails to load stays silent, and its demo plays on
      // without it; the next turn on tries again.
      .catch(() => this.#loadingClips.delete(clipUrl));
    this.#loadingClips.set(clipUrl, loadingClip);
  }
}

function soundEffectUrlOf(soundEffect) {
  return `/assets/demo/sounds/${soundEffect}.mp3`;
}

function fetchClip(clipUrl) {
  return fetch(clipUrl).then((response) => {
    if (!response.ok) {
      throw new Error(`${clipUrl}: ${response.status}`);
    }
    return response.arrayBuffer();
  });
}
