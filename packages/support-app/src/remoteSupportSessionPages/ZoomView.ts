/** A width and a height, in CSS pixels. */
interface Size {
  width: number;
  height: number;
}

/**
 * The largest zoom, at which a large screen's small text reads well on a phone:
 * a 4K screen, 3840 pixels wide, fitted across a phone's 390 shows each of its
 * pixels on about one of the page's, which the phone draws with two or three of
 * its own; a screen 1920 wide gets two of the page's.
 */
const MAXIMUM_SCALE = 10;

/**
 * How the screen's video lies in the stage: `scale` times its fitted size,
 * which fits the whole video in the stage, with its top left corner at `x` and
 * `y` from the stage's. Along each side, a video smaller than the stage stays
 * centred, and a larger one always covers it.
 */
export default class ZoomView {
  scale: number;
  x: number;
  y: number;

  constructor(scale: number, x: number, y: number) {
    this.scale = scale;
    this.x = x;
    this.y = y;
  }

  /** The whole video, centred in the stage. */
  static fitted(stage: Size, fittedVideo: Size): ZoomView {
    return new ZoomView(1, 0, 0).#clamped(stage, fittedVideo);
  }

  /**
   * The view at `scale`, which keeps the point of the video under the stage's
   * point `focusX`, `focusY` where it is, as far as the stage allows.
   */
  zoomedAround(
    focusX: number,
    focusY: number,
    scale: number,
    stage: Size,
    fittedVideo: Size,
  ): ZoomView {
    const newScale = Math.min(MAXIMUM_SCALE, Math.max(1, scale));
    const ratio = newScale / this.scale;
    return new ZoomView(
      newScale,
      focusX - (focusX - this.x) * ratio,
      focusY - (focusY - this.y) * ratio,
    ).#clamped(stage, fittedVideo);
  }

  /**
   * The view `fraction` of the way from this one to `target`, each point of the
   * video moving in a straight line between where the two show it.
   */
  towards(target: ZoomView, fraction: number): ZoomView {
    const between = (from: number, to: number) => from + (to - from) * fraction;
    return new ZoomView(
      between(this.scale, target.scale),
      between(this.x, target.x),
      between(this.y, target.y),
    );
  }

  pannedBy(
    deltaX: number,
    deltaY: number,
    stage: Size,
    fittedVideo: Size,
  ): ZoomView {
    return new ZoomView(this.scale, this.x + deltaX, this.y + deltaY).#clamped(
      stage,
      fittedVideo,
    );
  }

  /** The part of the video in view, in fractions of its width and height. */
  visiblePart(
    stage: Size,
    fittedVideo: Size,
  ): { left: number; top: number; width: number; height: number } {
    const width = fittedVideo.width * this.scale;
    const height = fittedVideo.height * this.scale;
    // A clamped view never shows past the video's edges.
    return {
      left: Math.max(0, -this.x / width),
      top: Math.max(0, -this.y / height),
      width: Math.min(1, stage.width / width),
      height: Math.min(1, stage.height / height),
    };
  }

  #clamped(stage: Size, fittedVideo: Size): ZoomView {
    const along = (position: number, stageSide: number, videoSide: number) =>
      videoSide <= stageSide
        ? (stageSide - videoSide) / 2
        : Math.min(0, Math.max(stageSide - videoSide, position));
    return new ZoomView(
      this.scale,
      along(this.x, stage.width, fittedVideo.width * this.scale),
      along(this.y, stage.height, fittedVideo.height * this.scale),
    );
  }
}
