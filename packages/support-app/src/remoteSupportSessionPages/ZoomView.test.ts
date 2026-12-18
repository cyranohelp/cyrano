import { expect, it } from "vitest";
import ZoomView from "./ZoomView.ts";

it("centres the whole video in the stage when fitted", () => {
  // Exercise
  const zoomView = ZoomView.fitted(
    { width: 390, height: 668 },
    { width: 390, height: 244 },
  );

  // Verify
  expect(zoomView).toEqual(new ZoomView(1, 0, 212));
});

it("keeps the point under the fingers where it is when zooming", () => {
  // Setup SUT
  const stage = { width: 390, height: 668 };
  const fittedVideo = { width: 390, height: 244 };
  const zoomView = ZoomView.fitted(stage, fittedVideo);

  // Exercise
  const zoomedView = zoomView.zoomedAround(195, 334, 2, stage, fittedVideo);

  // Verify
  expect(zoomedView).toEqual(new ZoomView(2, -195, 90));
});

it("stops panning at the video's edges", () => {
  // Setup SUT
  const stage = { width: 390, height: 668 };
  const fittedVideo = { width: 390, height: 244 };
  const zoomedView = ZoomView.fitted(stage, fittedVideo).zoomedAround(
    195,
    334,
    3,
    stage,
    fittedVideo,
  );

  // Exercise
  const pannedView = zoomedView.pannedBy(-2000, 0, stage, fittedVideo);

  // Verify
  expect(pannedView.x).toBe(390 - 390 * 3);
});

it("shows which part of the video is in view", () => {
  // Setup SUT
  const stage = { width: 390, height: 668 };
  const fittedVideo = { width: 390, height: 244 };

  // Exercise
  const visiblePart = new ZoomView(2, -195, 90).visiblePart(stage, fittedVideo);

  // Verify
  expect(visiblePart).toEqual({ left: 0.25, top: 0, width: 0.5, height: 1 });
});

it("lies between two views partway from one to the other", () => {
  // Setup SUT
  const zoomView = new ZoomView(1, 0, 212);

  // Exercise
  const partwayView = zoomView.towards(new ZoomView(3, -390, -100), 0.25);

  // Verify
  expect(partwayView).toEqual(new ZoomView(1.5, -97.5, 134));
});

it("zooms in no further than ten times the fitted video", () => {
  // Setup SUT
  const stage = { width: 390, height: 668 };
  const fittedVideo = { width: 390, height: 244 };
  const zoomView = ZoomView.fitted(stage, fittedVideo);

  // Exercise
  const zoomedView = zoomView.zoomedAround(195, 334, 25, stage, fittedVideo);

  // Verify
  expect(zoomedView.scale).toBe(10);
});
