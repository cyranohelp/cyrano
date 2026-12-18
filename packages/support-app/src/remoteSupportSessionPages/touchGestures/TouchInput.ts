import type ClientPoint from "../ClientPoint.ts";

/**
 * What a finger did on the screen: touched, moved or lifted at `point`, at the
 * time `at` in milliseconds; or the system took its touch. `hold` is the end of
 * the wait that a finger kept still makes a long press.
 */
type TouchInput =
  | {
      type: "down" | "move" | "up";
      pointerId: number;
      point: ClientPoint;
      at: number;
    }
  | { type: "cancel"; pointerId: number }
  | { type: "hold" };

export default TouchInput;
