import { useEffect, useRef, useState } from "react";
import type { PointerEvent } from "react";
import type PointerRect from "../remoteSupportSession/PointerRect.ts";
import type RemoteSupportSession from "../remoteSupportSession/RemoteSupportSession.ts";
import useTexts from "../texts/useTexts.ts";
import type ClientPoint from "./ClientPoint.ts";
import GestureHints from "./GestureHints.tsx";
import pointerRectBetween from "./pointerRectBetween.ts";
import useTouchGestures from "./touchGestures/useTouchGestures.ts";
import useZoomAnimation from "./touchGestures/useZoomAnimation.ts";
import useStageLayout from "./useStageLayout.ts";
import ZoomView from "./ZoomView.ts";

interface Props {
  remoteSupportSession: RemoteSupportSession;
  /** What pointing does, for assistive technologies. */
  hint: string;
  /**
   * Whether the hint shows as a tooltip too, where the main pointer hovers: a
   * finger never shows it.
   */
  hintTooltip: boolean;
  /** Told the video's own size, and each change of it. */
  onVideoSize: (videoSize: { width: number; height: number }) => void;
}

/** A mouse that moved farther than this, in pixels, drew rather than clicked. */
const CLICK_SLOP_PIXELS = 5;

/**
 * The user's screen, as large as the stage allows. Each pointer event says what
 * made it, so that a laptop with a touch screen takes both: a mouse or a
 * touchpad clicks a spot, or drags across an area, to point at it; a finger, or
 * a pen, looks, zooming and panning, and points only with a long press, lifted
 * in place or dragged across an area. What is drawn shows as it is drawn; the
 * user's screen then shows the desktop app's own mark, which the video
 * carries.
 */
export default function ScreenView({
  remoteSupportSession,
  hint,
  hintTooltip,
  onVideoSize,
}: Props) {
  const { remoteSupportSession: texts } = useTexts();
  const [stageElement, setStageElement] = useState<HTMLElement | null>(null);
  const [videoElement, setVideoElement] = useState<HTMLVideoElement | null>(
    null,
  );
  const [screenElement, setScreenElement] = useState<HTMLElement | null>(null);
  const { stage, video, fittedVideo } = useStageLayout(
    stageElement,
    videoElement,
  );
  const [zoomView, setZoomView] = useState(new ZoomView(1, 0, 0));
  const zoomAnimation = useZoomAnimation(setZoomView);
  /** The rectangle being drawn, shown until it is sent. */
  const [drawnRect, setDrawnRect] = useState<PointerRect | null>(null);
  /** Where the mouse was pressed, while it is. */
  const mouseDown = useRef<ClientPoint | null>(null);
  const shownView =
    zoomView.scale === 1 ? ZoomView.fitted(stage, fittedVideo) : zoomView;

  useEffect(() => {
    onVideoSize({ width: video.width, height: video.height });
  }, [onVideoSize, video.width, video.height]);

  useEffect(() => {
    if (videoElement !== null) {
      videoElement.srcObject = remoteSupportSession.remoteStream;
    }
  }, [videoElement, remoteSupportSession]);

  /** The rectangle between two points of the page, in fractions of the video. */
  const rectBetween = (from: ClientPoint, to: ClientPoint) => {
    // The screen's bounds include its zoom, so fractions of them are
    // fractions of the video.
    const bounds = screenElement?.getBoundingClientRect();
    return bounds === undefined ? null : pointerRectBetween(bounds, from, to);
  };

  const draw = (from: ClientPoint, to: ClientPoint) =>
    setDrawnRect(rectBetween(from, to));

  const pointBetween = (from: ClientPoint, to: ClientPoint) => {
    setDrawnRect(null);
    const pointerRect = rectBetween(from, to);
    if (pointerRect !== null) {
      remoteSupportSession.pointAt(pointerRect);
    }
  };

  const touchGestures = useTouchGestures({
    stageElement,
    stage,
    fittedVideo,
    shownView,
    zoomAnimation,
    updateZoomView: (update) =>
      setZoomView((zoomView) =>
        update(
          zoomView.scale === 1 ? ZoomView.fitted(stage, fittedVideo) : zoomView,
        ),
      ),
    onDraw: draw,
    onMark: pointBetween,
    onDrawCancel: () => setDrawnRect(null),
  });

  /** A press, drag and release of the mouse's main button. */
  const mouseGestures = {
    onPointerDown: (event: PointerEvent<HTMLElement>) => {
      if (event.button !== 0) {
        return;
      }
      event.currentTarget.setPointerCapture(event.pointerId);
      mouseDown.current = { clientX: event.clientX, clientY: event.clientY };
    },
    onPointerMove: (event: PointerEvent<HTMLElement>) => {
      const from = mouseDown.current;
      if (
        from !== null &&
        Math.hypot(event.clientX - from.clientX, event.clientY - from.clientY) >
          CLICK_SLOP_PIXELS
      ) {
        draw(from, event);
      }
    },
    onPointerUp: (event: PointerEvent<HTMLElement>) => {
      const from = mouseDown.current;
      mouseDown.current = null;
      if (from === null) {
        return;
      }
      const moved =
        Math.hypot(event.clientX - from.clientX, event.clientY - from.clientY) >
        CLICK_SLOP_PIXELS;
      pointBetween(from, moved ? event : from);
    },
    onPointerCancel: () => {
      mouseDown.current = null;
      setDrawnRect(null);
    },
  };

  /**
   * Hands each pointer event to the mouse's gestures or to the fingers'. A pen
   * makes the fingers' gestures: it taps, holds and drags as a finger does,
   * which the gesture hints of a tablet, where pens are, describe.
   */
  const byPointerType =
    (
      handler:
        | "onPointerDown"
        | "onPointerMove"
        | "onPointerUp"
        | "onPointerCancel",
    ) =>
    (event: PointerEvent<HTMLElement>) =>
      (event.pointerType === "mouse" ? mouseGestures : touchGestures)[handler](
        event,
      );
  const visiblePart = shownView.visiblePart(stage, fittedVideo);

  return (
    <div
      ref={setStageElement}
      className="stage"
      onPointerDown={byPointerType("onPointerDown")}
      onPointerMove={byPointerType("onPointerMove")}
      onPointerUp={byPointerType("onPointerUp")}
      onPointerCancel={byPointerType("onPointerCancel")}
    >
      <div
        ref={setScreenElement}
        className="screen"
        role="img"
        aria-label={hint}
        title={hintTooltip ? hint : undefined}
        style={{
          width: fittedVideo.width,
          height: fittedVideo.height,
          transform: `translate(${shownView.x}px, ${shownView.y}px) scale(${shownView.scale})`,
        }}
      >
        <video ref={setVideoElement} autoPlay playsInline muted />
        {drawnRect !== null && (
          <div
            className="drawn-rect"
            aria-hidden="true"
            style={{
              left: `${drawnRect.x * 100}%`,
              top: `${drawnRect.y * 100}%`,
              width: `${drawnRect.width * 100}%`,
              height: `${drawnRect.height * 100}%`,
              // The desktop app's ring, whatever the zoom.
              borderWidth: 5 / shownView.scale,
              borderRadius: 14 / shownView.scale,
            }}
          />
        )}
      </div>
      {shownView.scale === 1 && <GestureHints />}
      {shownView.scale > 1 && (
        <button
          type="button"
          className="minimap"
          aria-label={texts.showWholeScreen}
          onPointerDown={(event) => event.stopPropagation()}
          onPointerUp={(event) => event.stopPropagation()}
          onClick={() => {
            zoomAnimation.stop();
            setZoomView(new ZoomView(1, 0, 0));
          }}
        >
          <span className="minimap-screen" aria-hidden="true">
            <span
              className="minimap-view"
              style={{
                left: `${visiblePart.left * 100}%`,
                top: `${visiblePart.top * 100}%`,
                width: `${visiblePart.width * 100}%`,
                height: `${visiblePart.height * 100}%`,
              }}
            />
          </span>
        </button>
      )}
    </div>
  );
}
