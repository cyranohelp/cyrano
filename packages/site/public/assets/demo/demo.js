// The home page's demos: a small state machine that steps the chosen demo's
// root through its phases, one after the other, by setting `data-phase`, and
// the switch that chooses the demo. Every element marked with a demo's name in
// `data-demo` (the demo, and the question in the hero's speech bubble) shows
// only while that demo is chosen, and the switch's button whose value is its
// name is pressed. The stylesheets beside this file draw each phase and
// animate the change from one to the next, and `home.css` writes out the
// speech bubble in step with them.
//
// Three seconds after the visitor can first see the demo (the page in front,
// its window focused and the demo's screen mostly in view) the first demo
// plays, then goes back to its first phase; the switch moves on to the next
// demo, which rests a moment, plays, and so on, in a loop. A button of the
// switch chooses its demo and plays it, and the loop goes on from there. The
// button of the demo that is playing pauses it where it is, its sound and its
// movements, and shows a play sign; pressed again, it resumes it. A demo
// pauses so too as soon as the visitor can no longer see it, and stays paused
// until they resume it. With reduced motion a demo waits on its
// first phase under its play button instead: when the visitor presses it, or
// the demo's button in the switch, the demo plays once, marked by
// `data-playing`, its phases changing without moving, and then waits again,
// without moving on. The text it shows lives in the page, never here.
//
// The demos play silent until the visitor plays one, by its button in the
// switch or its play button: then they speak, and the mouse clicks, unless
// the visitor has turned the sound off with the sound button.

import DEMO_PHASES from "./demo-phases.js";
import DemoSchedule from "./demo-schedule.js";
import DemoSight from "./demo-sight.js";
import DemoSound from "./demo-sound.js";

const FIRST_PLAY_DELAY = 3000;
const REST_BETWEEN_PLAYS = 300;
// From a button of the switch to its demo's first phase, so that the demo
// shows its first phase before it plays, even when it was playing.
const CHOSEN_DEMO_DELAY = 300;

const prefersReducedMotion = matchMedia(
  "(prefers-reduced-motion: reduce)",
).matches;

const demos = [...document.querySelectorAll("figure.demo")];
const demoSwitchButtons = [...document.querySelectorAll(".demo-switch-button")];
const demoSound = new DemoSound(
  document.querySelector(".hero-scene"),
  [...document.querySelectorAll(".demo-sound")],
  demos,
);
// Whether the visitor has turned the sound off: playing a demo then leaves it
// off.
let soundTurnedOffByVisitor = false;
let chosenDemo = demos.find((demo) => !demo.hidden);
let firstPlayTimeout;

// The movements of the chosen demo and of its speech bubble, which a pause
// holds: the stylesheets' transitions and animations, as the Web Animations
// API exposes them, those waiting for their delay included. A pause holds
// only those running, and a resume plays only those it held: played again, a
// finished one would start over, and what it hid would show again.
function chosenDemoAnimations(playState) {
  return [
    ...document.querySelectorAll(`[data-demo="${chosenDemo.dataset.demo}"]`),
  ]
    .flatMap((demoElement) => demoElement.getAnimations({ subtree: true }))
    .filter((animation) => animation.playState === playState);
}

const demoSchedule = new DemoSchedule(
  () => {
    for (const animation of chosenDemoAnimations("running")) {
      animation.pause();
    }
    demoSound.pause();
    chosenDemoSwitchButton().setAttribute("data-paused", "");
  },
  () => {
    for (const animation of chosenDemoAnimations("paused")) {
      animation.play();
    }
    demoSound.resume();
    chosenDemoSwitchButton().removeAttribute("data-paused");
  },
);

function chosenDemoSwitchButton() {
  return demoSwitchButtons.find(
    (demoSwitchButton) => demoSwitchButton.value === chosenDemo.dataset.demo,
  );
}

function choose(demo) {
  chosenDemo = demo;
  for (const demoElement of document.querySelectorAll("[data-demo]")) {
    demoElement.hidden = demoElement.dataset.demo !== demo.dataset.demo;
  }
  for (const demoSwitchButton of demoSwitchButtons) {
    demoSwitchButton.setAttribute(
      "aria-pressed",
      String(demoSwitchButton.value === demo.dataset.demo),
    );
  }
}

function play(demo, phaseIndex) {
  const demoPhases = DEMO_PHASES[demo.dataset.demo];
  if (phaseIndex === demoPhases.length) {
    demo.dataset.phase = "start";
    if (prefersReducedMotion) {
      demo.removeAttribute("data-playing");
    } else {
      const nextDemo = demos[(demos.indexOf(demo) + 1) % demos.length];
      choose(nextDemo);
      demoSchedule.after(REST_BETWEEN_PLAYS, () => play(nextDemo, 0));
    }
    return;
  }
  const demoPhase = demoPhases[phaseIndex];
  demo.dataset.phase = demoPhase.phase;
  demoSchedule.after(demoSound.playPhase(demo, demoPhase), () =>
    play(demo, phaseIndex + 1),
  );
}

// Stops the chosen demo, wherever it is, paused or not, and plays the given
// one from its start.
function playFromStart(demo, delay) {
  clearTimeout(firstPlayTimeout);
  demoSound.stop();
  demoSchedule.resume();
  chosenDemo.dataset.phase = "start";
  chosenDemo.removeAttribute("data-playing");
  choose(demo);
  if (prefersReducedMotion) {
    demo.setAttribute("data-playing", "");
  }
  demoSchedule.after(delay, () => play(demo, 0));
}

for (const demoSwitchButton of demoSwitchButtons) {
  demoSwitchButton.addEventListener("click", () => {
    const demo = demos.find(
      (candidateDemo) => candidateDemo.dataset.demo === demoSwitchButton.value,
    );
    if (demo === chosenDemo && demoSchedule.isPaused) {
      turnOnSoundUnlessTurnedOff();
      demoSchedule.resume();
    } else if (demo === chosenDemo && demo.dataset.phase !== "start") {
      demoSchedule.pause();
    } else {
      turnOnSoundUnlessTurnedOff();
      playFromStart(demo, CHOSEN_DEMO_DELAY);
    }
  });
}

function turnOnSoundUnlessTurnedOff() {
  if (!soundTurnedOffByVisitor) {
    demoSound.turnOn();
  }
}

for (const soundButton of document.querySelectorAll(".demo-sound")) {
  soundButton.addEventListener("click", () => {
    soundTurnedOffByVisitor = demoSound.isOn;
    if (demoSound.isOn) {
      demoSound.turnOff();
    } else {
      demoSound.turnOn();
    }
  });
}

// Pauses the demo as soon as it can no longer be seen; never resumes it,
// which only the visitor does. Before the loop has started, its first play
// waits for the demo to be seen.
function followWhetherSeen() {
  if (demoSight.canBeSeen) {
    startFirstPlay();
  } else {
    clearTimeout(firstPlayTimeout);
    firstPlayTimeout = undefined;
    if (demoSchedule.hasNextStep) {
      demoSchedule.pause();
    }
  }
}

function startFirstPlay() {
  // With reduced motion nothing plays by itself; and a button of the switch
  // pressed before the page loaded, or before the demo was seen, has already
  // started the loop.
  if (
    prefersReducedMotion ||
    demoSchedule.hasStarted ||
    firstPlayTimeout !== undefined ||
    document.readyState !== "complete"
  ) {
    return;
  }
  firstPlayTimeout = setTimeout(() => {
    if (!demoSchedule.hasStarted) {
      play(chosenDemo, 0);
    }
  }, FIRST_PLAY_DELAY);
}

const demoSight = new DemoSight(demos, () => chosenDemo, followWhetherSeen);

if (prefersReducedMotion) {
  for (const demo of demos) {
    demo.querySelector(".demo-play").addEventListener("click", () => {
      turnOnSoundUnlessTurnedOff();
      playFromStart(demo, 0);
    });
  }
}
