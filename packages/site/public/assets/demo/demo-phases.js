// Each demo's phases, for `demo.js` and `demo-sound.js`, each lasting its
// duration, in milliseconds. Listening lasts as long as the request takes to
// be written out, `WRITING_TIME` in `src/components/writtenOutCharacters.ts`,
// and a beat more; so does the remote support demo's asking phase, while the
// user asks the helper. A phase may start a clip of the demo's own, after its
// delay: the user says his request, Cyrano reads aloud what the panel shows,
// and the helper answers, each answer a pause after the question. A phase in which the user clicks plays the mouse's click at each
// of its delays, when the click's ring lands in the stylesheets. Of the
// desktop app's sound effects, which would distract from the voices, the
// demos play only the ringtone, as the helper call rings; a phase
// with a sound effect lasts as long as it too, and a beat more, so that the
// ringing phase, of no duration of its own, passes at once while the sound is
// off.
export default {
  guide: [
    { phase: "pressing", duration: 1000 },
    { phase: "listening", duration: 2100, clip: "request" },
    { phase: "step-1", duration: 2800, clip: "first-step", clipDelay: 300 },
    { phase: "click-1", duration: 1700, clicks: [900] },
    { phase: "step-2", duration: 2800, clip: "second-step" },
    { phase: "click-2", duration: 2400, clicks: [900, 1150] },
    { phase: "done", duration: 2400, clip: "done" },
    { phase: "end", duration: 1000 },
  ],
  scam: [
    { phase: "pressing", duration: 1000 },
    { phase: "listening", duration: 2100, clip: "request" },
    { phase: "caution", duration: 6000, clip: "caution", clipDelay: 300 },
    { phase: "end", duration: 1000 },
  ],
  error: [
    { phase: "pressing", duration: 1000 },
    { phase: "listening", duration: 2100, clip: "request" },
    {
      phase: "explaining",
      duration: 5600,
      clip: "explanation",
      clipDelay: 300,
    },
    { phase: "end", duration: 1000 },
  ],
  "remote-support": [
    {
      phase: "ringing",
      duration: 2000,
      soundEffect: "ringtone",
      clicks: [1400],
    },
    { phase: "connected", duration: 1200 },
    { phase: "asking", duration: 2100, clip: "request" },
    { phase: "pointing", duration: 3000, clip: "reply", clipDelay: 300 },
    { phase: "click", duration: 2600, clicks: [900] },
    { phase: "end", duration: 1000 },
  ],
};
