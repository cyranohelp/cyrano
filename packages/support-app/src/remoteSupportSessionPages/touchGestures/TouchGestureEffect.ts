import type ClientPoint from "../ClientPoint.ts";

/** What a touch does to the screen, in points of the page. */
type TouchGestureEffect =
  /** Looking: moves the zoomed screen by this many pixels. */
  | { type: "pan"; deltaX: number; deltaY: number }
  /**
   * Looking: zooms by `scaleFactor` around `from`, the fingers' midpoint
   * before, then moves the screen by as far as it went to `to`.
   */
  | { type: "pinch"; from: ClientPoint; to: ClientPoint; scaleFactor: number }
  /** Looking: zooms in around `at`, or back out to the whole screen. */
  | { type: "toggleZoom"; at: ClientPoint }
  /** Drawing: the rectangle from `from` to `to`, as the finger drags. */
  | { type: "draw"; from: ClientPoint; to: ClientPoint }
  /**
   * Drawing ended: the finger lifted at `to`, which marks the rectangle from
   * `from`, empty when it lifted where it was held.
   */
  | { type: "mark"; from: ClientPoint; to: ClientPoint }
  /**
   * Drawing stopped without marking: a second finger came, or the system took
   * the touch.
   */
  | { type: "cancelDrawing" };

export default TouchGestureEffect;
