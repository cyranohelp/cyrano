import type PointerRect from "../remoteSupportSession/PointerRect.ts";
import type ClientPoint from "./ClientPoint.ts";

interface Bounds {
  left: number;
  top: number;
  width: number;
  height: number;
}

/**
 * The rectangle of the video between `from` and `to`, two points of the page,
 * in fractions of the video, whose bounds on the page are `bounds`, zoom
 * included: empty when the two are the same point. The part outside the video
 * is cut off. Null when `from` is outside the video, or it has no size yet.
 */
export default function pointerRectBetween(
  bounds: Bounds,
  from: ClientPoint,
  to: ClientPoint,
): PointerRect | null {
  if (bounds.width === 0 || bounds.height === 0) {
    return null;
  }
  const fraction = (point: ClientPoint) => ({
    x: (point.clientX - bounds.left) / bounds.width,
    y: (point.clientY - bounds.top) / bounds.height,
  });
  const start = fraction(from);
  if (start.x < 0 || start.x > 1 || start.y < 0 || start.y > 1) {
    return null;
  }
  const end = fraction(to);
  const clamp = (value: number) => Math.min(1, Math.max(0, value));
  const left = clamp(Math.min(start.x, end.x));
  const top = clamp(Math.min(start.y, end.y));
  return {
    x: left,
    y: top,
    width: clamp(Math.max(start.x, end.x)) - left,
    height: clamp(Math.max(start.y, end.y)) - top,
  };
}
