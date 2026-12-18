import { expect, it } from "vitest";
import toolbarPlacement from "./toolbarPlacement.ts";

it("puts the toolbar upright on the right of the screen when the window has room beside it", () => {
  // Exercise
  const placement = toolbarPlacement(
    { width: 1280, height: 600 },
    { width: 1600, height: 1000 },
  );

  // Verify
  expect(placement).toEqual({
    orientation: "vertical",
    reservedRight: 94,
    reservedBottom: 0,
    centre: { x: 1120, y: 300 },
  });
});

it("puts the toolbar across under the screen when the window has room below it", () => {
  // Exercise
  const placement = toolbarPlacement(
    { width: 800, height: 700 },
    { width: 1600, height: 1000 },
  );

  // Verify
  expect(placement).toEqual({
    orientation: "horizontal",
    reservedRight: 0,
    reservedBottom: 94,
    centre: { x: 400, y: 600 },
  });
});

it("puts the toolbar across the screen's bottom when the window has no room around it", () => {
  // Exercise
  const placement = toolbarPlacement(
    { width: 1280, height: 800 },
    { width: 1600, height: 1000 },
  );

  // Verify
  expect(placement).toEqual({
    orientation: "horizontal",
    reservedRight: 0,
    reservedBottom: 0,
    centre: { x: 640, y: 745 },
  });
});

it("lays the toolbar across when the window is too short for it upright", () => {
  // Exercise
  const placement = toolbarPlacement(
    { width: 1280, height: 300 },
    { width: 1600, height: 1000 },
  );

  // Verify
  expect(placement.orientation).toBe("horizontal");
});
