import { expect, it } from "vitest";
import pointerRectBetween from "./pointerRectBetween.ts";

it("makes a click an empty rectangle at its point", () => {
  // Exercise
  const pointerRect = pointerRectBetween(
    { left: 100, top: 50, width: 400, height: 200 },
    { clientX: 200, clientY: 100 },
    { clientX: 200, clientY: 100 },
  );

  // Verify
  expect(pointerRect).toEqual({ x: 0.25, y: 0.25, width: 0, height: 0 });
});

it("makes a drag up and to the left the rectangle between its two points", () => {
  // Exercise
  const pointerRect = pointerRectBetween(
    { left: 100, top: 50, width: 400, height: 200 },
    { clientX: 300, clientY: 150 },
    { clientX: 200, clientY: 100 },
  );

  // Verify
  expect(pointerRect).toEqual({ x: 0.25, y: 0.25, width: 0.25, height: 0.25 });
});

it("cuts off the part of a drag outside the video", () => {
  // Exercise
  const pointerRect = pointerRectBetween(
    { left: 100, top: 50, width: 400, height: 200 },
    { clientX: 400, clientY: 150 },
    { clientX: 700, clientY: 400 },
  );

  // Verify
  expect(pointerRect).toEqual({ x: 0.75, y: 0.5, width: 0.25, height: 0.5 });
});

it("points at nothing when the drag starts outside the video", () => {
  // Exercise
  const pointerRect = pointerRectBetween(
    { left: 100, top: 50, width: 400, height: 200 },
    { clientX: 50, clientY: 100 },
    { clientX: 200, clientY: 100 },
  );

  // Verify
  expect(pointerRect).toBeNull();
});
