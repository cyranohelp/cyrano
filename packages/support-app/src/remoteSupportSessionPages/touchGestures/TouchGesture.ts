import type ClientPoint from "../ClientPoint.ts";
import type TouchGestureEffect from "./TouchGestureEffect.ts";
import type TouchInput from "./TouchInput.ts";

interface Finger {
  pointerId: number;
  point: ClientPoint;
}

/** A finger that touched and lifted, `at`, without moving or being held. */
interface Tap {
  point: ClientPoint;
  at: number;
}

/**
 * What the fingers on the screen do. Looking, the default, zooms and pans;
 * drawing, which a long press starts, marks a rectangle.
 */
type Mode =
  /** No finger touches. */
  | { type: "idle" }
  /** One finger touched and stays still: a tap, or a long press to come. */
  | { type: "pressing"; start: ClientPoint; startedAt: number }
  /** Looking: one finger drags the zoomed screen. */
  | { type: "panning" }
  /** Looking: two fingers zoom and drag. */
  | { type: "pinching" }
  /** Drawing: the finger held at `start` drags the rectangle's other corner. */
  | { type: "drawing"; start: ClientPoint };

/** A gesture after an input, and what that input does to the screen. */
interface Step {
  touchGesture: TouchGesture;
  effect: TouchGestureEffect | null;
}

/** A finger's touch, move or lift. */
type FingerInput = Extract<TouchInput, { at: number }>;

/** A finger that moved farther than this drags rather than taps. */
const TAP_SLOP_PIXELS = 12;
/** A finger held still this long starts drawing. */
const HOLD_MILLISECONDS = 450;
/** Taps this close, in time from lift to touch, make a double tap. */
const DOUBLE_TAP_MILLISECONDS = 300;
const DOUBLE_TAP_PIXELS = 40;

/**
 * The gesture of the fingers on the screen: a state machine that each touch,
 * move and lift steps, telling the effect on the screen. The caller keeps the
 * time: it steps with a `hold` at `holdsAt`.
 */
export default class TouchGesture {
  #fingers: Finger[];
  #mode: Mode;
  #lastTap: Tap | null;

  private constructor(fingers: Finger[], mode: Mode, lastTap: Tap | null) {
    this.#fingers = fingers;
    this.#mode = mode;
    this.#lastTap = lastTap;
  }

  /** No finger on the screen. */
  static idle(): TouchGesture {
    return new TouchGesture([], { type: "idle" }, null);
  }

  /** When the finger that stays still becomes a long press; null without one. */
  get holdsAt(): number | null {
    return this.#mode.type === "pressing"
      ? this.#mode.startedAt + HOLD_MILLISECONDS
      : null;
  }

  /** The gesture after `touchInput`, and what it does to the screen. */
  step(touchInput: TouchInput): Step {
    if (touchInput.type === "hold") {
      return this.#hold();
    }
    const finger = this.#fingers.find(
      (each) => each.pointerId === touchInput.pointerId,
    );
    if (touchInput.type === "down") {
      return this.#down(touchInput);
    }
    // A finger that the gesture ignores, past the second, does nothing.
    if (finger === undefined) {
      return unchanged(this);
    }
    switch (touchInput.type) {
      case "move":
        return this.#move(touchInput, finger.point);
      case "up":
        return this.#up(touchInput);
      case "cancel":
        return this.#cancel(touchInput.pointerId);
    }
  }

  #down({ pointerId, point, at }: FingerInput): Step {
    const finger = { pointerId, point };
    if (this.#fingers.length === 0) {
      const mode: Mode = { type: "pressing", start: point, startedAt: at };
      return unchanged(new TouchGesture([finger], mode, this.#lastTap));
    }
    if (this.#fingers.length === 1) {
      const fingers = [...this.#fingers, finger];
      return {
        touchGesture: new TouchGesture(fingers, { type: "pinching" }, null),
        effect:
          this.#mode.type === "drawing" ? { type: "cancelDrawing" } : null,
      };
    }
    // A third finger does nothing: the first two go on pinching.
    return unchanged(this);
  }

  #move({ pointerId, point }: FingerInput, previous: ClientPoint): Step {
    const fingers = this.#fingers.map((each) =>
      each.pointerId === pointerId ? { pointerId, point } : each,
    );
    const moved = (mode: Mode) =>
      new TouchGesture(fingers, mode, this.#lastTap);
    const pan: TouchGestureEffect = {
      type: "pan",
      deltaX: point.clientX - previous.clientX,
      deltaY: point.clientY - previous.clientY,
    };
    switch (this.#mode.type) {
      case "idle":
        return unchanged(moved(this.#mode));
      case "pressing":
        return distance(this.#mode.start, point) <= TAP_SLOP_PIXELS
          ? unchanged(moved(this.#mode))
          : { touchGesture: moved({ type: "panning" }), effect: pan };
      case "panning":
        return { touchGesture: moved(this.#mode), effect: pan };
      case "pinching": {
        const [first, second] = this.#fingers;
        const [newFirst, newSecond] = fingers;
        // Pinching always has two fingers: this only tells the type so.
        if (!first || !second || !newFirst || !newSecond) {
          return unchanged(moved(this.#mode));
        }
        const scaleFactor =
          distance(newFirst.point, newSecond.point) /
          Math.max(1, distance(first.point, second.point));
        return {
          touchGesture: moved(this.#mode),
          effect: {
            type: "pinch",
            from: midpoint(first.point, second.point),
            to: midpoint(newFirst.point, newSecond.point),
            scaleFactor,
          },
        };
      }
      case "drawing":
        return {
          touchGesture: moved(this.#mode),
          effect: { type: "draw", from: this.#mode.start, to: point },
        };
    }
  }

  #up({ pointerId, point, at }: FingerInput): Step {
    const fingers = this.#without(pointerId);
    const idle = new TouchGesture(fingers, { type: "idle" }, null);
    switch (this.#mode.type) {
      case "idle":
      case "panning":
        return unchanged(idle);
      case "pinching":
        // The finger left goes on dragging the screen.
        return unchanged(new TouchGesture(fingers, { type: "panning" }, null));
      case "pressing": {
        const { start, startedAt } = this.#mode;
        const lastTap = this.#lastTap;
        if (
          lastTap !== null &&
          startedAt - lastTap.at <= DOUBLE_TAP_MILLISECONDS &&
          distance(lastTap.point, start) <= DOUBLE_TAP_PIXELS
        ) {
          return {
            touchGesture: idle,
            effect: { type: "toggleZoom", at: start },
          };
        }
        // A single tap does nothing, but may be the first of a double tap.
        const tap = { point: start, at };
        return unchanged(new TouchGesture(fingers, { type: "idle" }, tap));
      }
      case "drawing":
        return {
          touchGesture: idle,
          effect: { type: "mark", from: this.#mode.start, to: point },
        };
    }
  }

  #cancel(pointerId: number): Step {
    const fingers = this.#without(pointerId);
    const mode: Mode =
      fingers.length === 0 ? { type: "idle" } : { type: "panning" };
    return {
      touchGesture: new TouchGesture(fingers, mode, null),
      effect: this.#mode.type === "drawing" ? { type: "cancelDrawing" } : null,
    };
  }

  #hold(): Step {
    if (this.#mode.type !== "pressing") {
      return unchanged(this);
    }
    const { start } = this.#mode;
    const mode: Mode = { type: "drawing", start };
    return {
      touchGesture: new TouchGesture(this.#fingers, mode, null),
      // The small square shows at once, so that the helper knows they draw.
      effect: { type: "draw", from: start, to: start },
    };
  }

  #without(pointerId: number): Finger[] {
    return this.#fingers.filter((each) => each.pointerId !== pointerId);
  }
}

function unchanged(touchGesture: TouchGesture): Step {
  return { touchGesture, effect: null };
}

function distance(from: ClientPoint, to: ClientPoint): number {
  return Math.hypot(to.clientX - from.clientX, to.clientY - from.clientY);
}

function midpoint(first: ClientPoint, second: ClientPoint): ClientPoint {
  return {
    clientX: (first.clientX + second.clientX) / 2,
    clientY: (first.clientY + second.clientY) / 2,
  };
}
