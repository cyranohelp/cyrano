import { expect, it } from "vitest";
import TouchGesture from "./TouchGesture.ts";
import type TouchInput from "./TouchInput.ts";

/** The gesture after each of `touchInputs` in turn, from no finger. */
function gestureAfter(touchInputs: TouchInput[]): TouchGesture {
  return touchInputs.reduce(
    (touchGesture, touchInput) => touchGesture.step(touchInput).touchGesture,
    TouchGesture.idle(),
  );
}

it("zooms where a finger taps twice", () => {
  // Setup SUT
  const touchGesture = gestureAfter([
    {
      type: "down",
      pointerId: 1,
      point: { clientX: 100, clientY: 200 },
      at: 0,
    },
    { type: "up", pointerId: 1, point: { clientX: 100, clientY: 200 }, at: 80 },
    {
      type: "down",
      pointerId: 2,
      point: { clientX: 104, clientY: 198 },
      at: 250,
    },
  ]);

  // Exercise
  const { effect } = touchGesture.step({
    type: "up",
    pointerId: 2,
    point: { clientX: 104, clientY: 198 },
    at: 320,
  });

  // Verify
  expect(effect).toEqual({
    type: "toggleZoom",
    at: { clientX: 104, clientY: 198 },
  });
});

it("does nothing when a finger taps once", () => {
  // Setup SUT
  const touchGesture = gestureAfter([
    {
      type: "down",
      pointerId: 1,
      point: { clientX: 100, clientY: 200 },
      at: 0,
    },
  ]);

  // Exercise
  const { effect } = touchGesture.step({
    type: "up",
    pointerId: 1,
    point: { clientX: 100, clientY: 200 },
    at: 80,
  });

  // Verify
  expect(effect).toBeNull();
});

it("does not zoom when the second tap comes long after the first", () => {
  // Setup SUT
  const touchGesture = gestureAfter([
    {
      type: "down",
      pointerId: 1,
      point: { clientX: 100, clientY: 200 },
      at: 0,
    },
    { type: "up", pointerId: 1, point: { clientX: 100, clientY: 200 }, at: 80 },
    {
      type: "down",
      pointerId: 2,
      point: { clientX: 100, clientY: 200 },
      at: 900,
    },
  ]);

  // Exercise
  const { effect } = touchGesture.step({
    type: "up",
    pointerId: 2,
    point: { clientX: 100, clientY: 200 },
    at: 960,
  });

  // Verify
  expect(effect).toBeNull();
});

it("becomes a long press 450 milliseconds after a finger touches", () => {
  // Exercise
  const touchGesture = gestureAfter([
    {
      type: "down",
      pointerId: 1,
      point: { clientX: 100, clientY: 200 },
      at: 1000,
    },
  ]);

  // Verify
  expect(touchGesture.holdsAt).toBe(1450);
});

it("starts drawing the small square when a finger is held still", () => {
  // Setup SUT
  const touchGesture = gestureAfter([
    {
      type: "down",
      pointerId: 1,
      point: { clientX: 100, clientY: 200 },
      at: 0,
    },
    {
      type: "move",
      pointerId: 1,
      point: { clientX: 104, clientY: 203 },
      at: 200,
    },
  ]);

  // Exercise
  const { effect } = touchGesture.step({ type: "hold" });

  // Verify
  expect(effect).toEqual({
    type: "draw",
    from: { clientX: 100, clientY: 200 },
    to: { clientX: 100, clientY: 200 },
  });
});

it("marks the small square when a held finger lifts where it was", () => {
  // Setup SUT
  const touchGesture = gestureAfter([
    {
      type: "down",
      pointerId: 1,
      point: { clientX: 100, clientY: 200 },
      at: 0,
    },
    { type: "hold" },
  ]);

  // Exercise
  const { effect } = touchGesture.step({
    type: "up",
    pointerId: 1,
    point: { clientX: 100, clientY: 200 },
    at: 600,
  });

  // Verify
  expect(effect).toEqual({
    type: "mark",
    from: { clientX: 100, clientY: 200 },
    to: { clientX: 100, clientY: 200 },
  });
});

it("draws the rectangle as a held finger drags", () => {
  // Setup SUT
  const touchGesture = gestureAfter([
    {
      type: "down",
      pointerId: 1,
      point: { clientX: 100, clientY: 200 },
      at: 0,
    },
    { type: "hold" },
  ]);

  // Exercise
  const { effect } = touchGesture.step({
    type: "move",
    pointerId: 1,
    point: { clientX: 180, clientY: 260 },
    at: 600,
  });

  // Verify
  expect(effect).toEqual({
    type: "draw",
    from: { clientX: 100, clientY: 200 },
    to: { clientX: 180, clientY: 260 },
  });
});

it("marks the rectangle that a held finger drags when it lifts", () => {
  // Setup SUT
  const touchGesture = gestureAfter([
    {
      type: "down",
      pointerId: 1,
      point: { clientX: 100, clientY: 200 },
      at: 0,
    },
    { type: "hold" },
    {
      type: "move",
      pointerId: 1,
      point: { clientX: 180, clientY: 260 },
      at: 600,
    },
  ]);

  // Exercise
  const { effect } = touchGesture.step({
    type: "up",
    pointerId: 1,
    point: { clientX: 190, clientY: 270 },
    at: 700,
  });

  // Verify
  expect(effect).toEqual({
    type: "mark",
    from: { clientX: 100, clientY: 200 },
    to: { clientX: 190, clientY: 270 },
  });
});

it("pans the screen when a finger drags at once", () => {
  // Setup SUT
  const touchGesture = gestureAfter([
    {
      type: "down",
      pointerId: 1,
      point: { clientX: 100, clientY: 200 },
      at: 0,
    },
  ]);

  // Exercise
  const { effect } = touchGesture.step({
    type: "move",
    pointerId: 1,
    point: { clientX: 130, clientY: 180 },
    at: 100,
  });

  // Verify
  expect(effect).toEqual({ type: "pan", deltaX: 30, deltaY: -20 });
});

it("does not draw when a finger dragged before the long press", () => {
  // Setup SUT
  const touchGesture = gestureAfter([
    {
      type: "down",
      pointerId: 1,
      point: { clientX: 100, clientY: 200 },
      at: 0,
    },
    {
      type: "move",
      pointerId: 1,
      point: { clientX: 130, clientY: 180 },
      at: 100,
    },
  ]);

  // Exercise
  const { effect } = touchGesture.step({ type: "hold" });

  // Verify
  expect(effect).toBeNull();
});

it("zooms by how far two fingers spread, around their midpoint", () => {
  // Setup SUT
  const touchGesture = gestureAfter([
    {
      type: "down",
      pointerId: 1,
      point: { clientX: 100, clientY: 200 },
      at: 0,
    },
    {
      type: "down",
      pointerId: 2,
      point: { clientX: 200, clientY: 200 },
      at: 20,
    },
  ]);

  // Exercise
  const { effect } = touchGesture.step({
    type: "move",
    pointerId: 2,
    point: { clientX: 300, clientY: 200 },
    at: 100,
  });

  // Verify
  expect(effect).toEqual({
    type: "pinch",
    from: { clientX: 150, clientY: 200 },
    to: { clientX: 200, clientY: 200 },
    scaleFactor: 2,
  });
});

it("stops drawing when a second finger touches", () => {
  // Setup SUT
  const touchGesture = gestureAfter([
    {
      type: "down",
      pointerId: 1,
      point: { clientX: 100, clientY: 200 },
      at: 0,
    },
    { type: "hold" },
  ]);

  // Exercise
  const { effect } = touchGesture.step({
    type: "down",
    pointerId: 2,
    point: { clientX: 200, clientY: 200 },
    at: 600,
  });

  // Verify
  expect(effect).toEqual({ type: "cancelDrawing" });
});

it("pans with the finger left when the other of a pinch lifts", () => {
  // Setup SUT
  const touchGesture = gestureAfter([
    {
      type: "down",
      pointerId: 1,
      point: { clientX: 100, clientY: 200 },
      at: 0,
    },
    {
      type: "down",
      pointerId: 2,
      point: { clientX: 200, clientY: 200 },
      at: 20,
    },
    {
      type: "up",
      pointerId: 2,
      point: { clientX: 200, clientY: 200 },
      at: 100,
    },
  ]);

  // Exercise
  const { effect } = touchGesture.step({
    type: "move",
    pointerId: 1,
    point: { clientX: 105, clientY: 210 },
    at: 150,
  });

  // Verify
  expect(effect).toEqual({ type: "pan", deltaX: 5, deltaY: 10 });
});
