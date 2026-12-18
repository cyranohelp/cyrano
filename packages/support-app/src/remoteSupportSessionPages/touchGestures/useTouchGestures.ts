import { useEffect, useRef } from "react";
import type { PointerEvent } from "react";
import type ClientPoint from "../ClientPoint.ts";
import ZoomView from "../ZoomView.ts";
import TouchGesture from "./TouchGesture.ts";
import type TouchGestureEffect from "./TouchGestureEffect.ts";
import type TouchInput from "./TouchInput.ts";

interface Size {
  width: number;
  height: number;
}

interface Options {
  /** The element whose pointer events the gestures take. */
  stageElement: HTMLElement | null;
  stage: Size;
  fittedVideo: Size;
  /** The zoom view that shows now, from which a double tap zooms. */
  shownView: ZoomView;
  /** Changes the zoom view that shows, from the one that shows now. */
  updateZoomView: (update: (zoomView: ZoomView) => ZoomView) => void;
  /** Moves the zoom view gradually, as a double tap does. */
  zoomAnimation: {
    animate: (from: ZoomView, to: ZoomView) => void;
    stop: () => void;
  };
  /** A held finger, from where it was held to where it is, as it moves. */
  onDraw: (from: ClientPoint, to: ClientPoint) => void;
  /** The held finger lifted, where it was: what it drew is marked. */
  onMark: (from: ClientPoint, to: ClientPoint) => void;
  /** A second finger came, or the system took the touch: drawing stops. */
  onDrawCancel: () => void;
}

/** How far a double tap zooms in. */
const DOUBLE_TAP_SCALE = 2.5;

/**
 * The fingers' gestures on the screen's video, which `TouchGesture` tells
 * apart: looking, a double tap zooms in or back out, gradually, until a finger
 * touches again and takes the screen from where it is; two fingers pinch, and
 * one finger pans; a long press draws, marking the small square where the
 * finger lifts in place, or the rectangle it drags. It takes the events of
 * touches and pens only: a mouse's draw at once.
 */
export default function useTouchGestures({
  stageElement,
  stage,
  fittedVideo,
  shownView,
  updateZoomView,
  zoomAnimation,
  onDraw,
  onMark,
  onDrawCancel,
}: Options) {
  const touchGesture = useRef(TouchGesture.idle());
  const holdTimeout = useRef<ReturnType<typeof setTimeout> | null>(null);

  const clearHoldTimeout = () => {
    if (holdTimeout.current !== null) {
      clearTimeout(holdTimeout.current);
      holdTimeout.current = null;
    }
  };

  useEffect(() => clearHoldTimeout, []);

  /** A point of the page, in the stage's pixels, as the zoom view takes it. */
  const stagePoint = (point: ClientPoint) => {
    const bounds = stageElement?.getBoundingClientRect();
    return {
      x: point.clientX - (bounds?.left ?? 0),
      y: point.clientY - (bounds?.top ?? 0),
    };
  };

  const apply = (effect: TouchGestureEffect) => {
    switch (effect.type) {
      case "pan":
        updateZoomView((zoomView) =>
          zoomView.pannedBy(effect.deltaX, effect.deltaY, stage, fittedVideo),
        );
        return;
      case "pinch": {
        const from = stagePoint(effect.from);
        const to = stagePoint(effect.to);
        updateZoomView((zoomView) =>
          zoomView
            .zoomedAround(
              from.x,
              from.y,
              zoomView.scale * effect.scaleFactor,
              stage,
              fittedVideo,
            )
            .pannedBy(to.x - from.x, to.y - from.y, stage, fittedVideo),
        );
        return;
      }
      case "toggleZoom": {
        const at = stagePoint(effect.at);
        zoomAnimation.animate(
          shownView,
          shownView.scale > 1
            ? ZoomView.fitted(stage, fittedVideo)
            : shownView.zoomedAround(
                at.x,
                at.y,
                DOUBLE_TAP_SCALE,
                stage,
                fittedVideo,
              ),
        );
        return;
      }
      case "draw":
        onDraw(effect.from, effect.to);
        return;
      case "mark":
        onMark(effect.from, effect.to);
        return;
      case "cancelDrawing":
        onDrawCancel();
        return;
    }
  };

  const step = (touchInput: TouchInput) => {
    if (touchInput.type === "down") {
      zoomAnimation.stop();
    }
    const previous = touchGesture.current;
    const { touchGesture: next, effect } = previous.step(touchInput);
    touchGesture.current = next;
    if (next.holdsAt !== previous.holdsAt) {
      clearHoldTimeout();
      if (next.holdsAt !== null) {
        holdTimeout.current = setTimeout(() => {
          holdTimeout.current = null;
          step({ type: "hold" });
        }, next.holdsAt - performance.now());
      }
    }
    if (effect !== null) {
      apply(effect);
    }
  };

  const fingerInput = (
    type: "down" | "move" | "up",
    event: PointerEvent<HTMLElement>,
  ): TouchInput => ({
    type,
    pointerId: event.pointerId,
    point: { clientX: event.clientX, clientY: event.clientY },
    at: performance.now(),
  });

  // A touch's pointer is captured by the element it touched, inside the
  // stage, from which its events reach the stage: the stage needs no capture
  // of its own.
  return {
    onPointerDown: (event: PointerEvent<HTMLElement>) =>
      step(fingerInput("down", event)),
    onPointerMove: (event: PointerEvent<HTMLElement>) =>
      step(fingerInput("move", event)),
    onPointerUp: (event: PointerEvent<HTMLElement>) =>
      step(fingerInput("up", event)),
    onPointerCancel: (event: PointerEvent<HTMLElement>) =>
      step({ type: "cancel", pointerId: event.pointerId }),
  };
}
