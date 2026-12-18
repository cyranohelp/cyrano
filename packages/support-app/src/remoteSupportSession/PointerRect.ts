/**
 * What the helper points at: a rectangle of the video, in fractions of its
 * width and height, empty where they clicked or tapped.
 */
interface PointerRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export default PointerRect;
