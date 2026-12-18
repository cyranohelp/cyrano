import { useEffect, useRef } from "react";
import type ZoomView from "../ZoomView.ts";

/** How long a double tap takes to zoom in or out. */
const DURATION_MILLISECONDS = 250;

/** Where the helper asked for less motion, the zoom changes at once. */
const REDUCED_MOTION_QUERY = "(prefers-reduced-motion: reduce)";

/** Fast at first, then slowing to a stop on the new view. */
function easedOut(progress: number): number {
  return 1 - (1 - progress) ** 3;
}

/**
 * Moves the zoom view to another, frame by frame, so that the helper follows
 * where a double tap took them; `stop` leaves it where it is, as another
 * gesture takes over from there.
 */
export default function useZoomAnimation(
  setZoomView: (zoomView: ZoomView) => void,
): { animate: (from: ZoomView, to: ZoomView) => void; stop: () => void } {
  const frameRequest = useRef<number | null>(null);

  const stop = () => {
    if (frameRequest.current !== null) {
      cancelAnimationFrame(frameRequest.current);
      frameRequest.current = null;
    }
  };

  useEffect(() => stop, []);

  const animate = (from: ZoomView, to: ZoomView) => {
    stop();
    if (matchMedia(REDUCED_MOTION_QUERY).matches) {
      setZoomView(to);
      return;
    }
    const startedAt = performance.now();
    const showFrame = (now: number) => {
      // A frame's time is when it began, which may come before `startedAt`.
      const elapsed = Math.max(0, now - startedAt);
      const progress = Math.min(1, elapsed / DURATION_MILLISECONDS);
      // The last frame shows `to` itself, which arithmetic may miss by a
      // hair: a scale of exactly 1 is the fitted view.
      setZoomView(progress < 1 ? from.towards(to, easedOut(progress)) : to);
      frameRequest.current =
        progress < 1 ? requestAnimationFrame(showFrame) : null;
    };
    frameRequest.current = requestAnimationFrame(showFrame);
  };

  return { animate, stop };
}
