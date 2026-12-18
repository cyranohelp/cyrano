// When the chosen demo takes its next step: the one timeout that leads to its
// next phase, or to the next play, and its pause. Scheduling a step cancels
// the one before, so that only one demo ever plays. A pause holds the demo
// where it is, its movements and its sound, until it is resumed, its next step
// after what remained of its wait.

export default class DemoSchedule {
  #timeout;
  #dueTime;
  /** The step to take once it is due, until it is taken. */
  #nextStep;
  #isPaused = false;
  #pausedRemainingTime;
  #hasStarted = false;
  /** What pauses and resumes the demo's movements and sound. */
  #pauseDemo;
  #resumeDemo;

  constructor(pauseDemo, resumeDemo) {
    this.#pauseDemo = pauseDemo;
    this.#resumeDemo = resumeDemo;
  }

  /** Whether any step was ever scheduled. */
  get hasStarted() {
    return this.#hasStarted;
  }

  /** Whether a step waits to be taken: the demo plays, or rests before it. */
  get hasNextStep() {
    return this.#nextStep !== undefined;
  }

  get isPaused() {
    return this.#isPaused;
  }

  /** Takes `step` in `delay` milliseconds, once the demo is not paused. */
  after(delay, step) {
    this.#hasStarted = true;
    clearTimeout(this.#timeout);
    this.#nextStep = step;
    if (this.#isPaused) {
      this.#pausedRemainingTime = delay;
      return;
    }
    this.#dueTime = performance.now() + delay;
    this.#timeout = setTimeout(() => {
      this.#nextStep = undefined;
      step();
    }, delay);
  }

  pause() {
    if (this.#isPaused) {
      return;
    }
    this.#isPaused = true;
    clearTimeout(this.#timeout);
    this.#pausedRemainingTime = Math.max(this.#dueTime - performance.now(), 0);
    this.#pauseDemo();
  }

  resume() {
    if (!this.#isPaused) {
      return;
    }
    this.#isPaused = false;
    this.#resumeDemo();
    if (this.#nextStep) {
      this.after(this.#pausedRemainingTime, this.#nextStep);
    }
  }
}
