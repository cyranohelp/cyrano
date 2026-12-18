import "../supportApp.css";
import { expect, it, vi } from "vitest";
import { render } from "vitest-browser-react";
import { userEvent } from "vitest/browser";
import type PointerRect from "../remoteSupportSession/PointerRect.ts";
import RemoteSupportSession from "../remoteSupportSession/RemoteSupportSession.ts";
import emulateReducedMotion from "../testing/emulateReducedMotion.ts";
import FakeDesktopApp from "../testing/FakeDesktopApp.ts";
import toneMicrophone from "../testing/toneMicrophone.ts";
import ScreenView from "./ScreenView.tsx";

/**
 * `pointerRect` with its fractions rounded to hundredths: the layout's whole
 * pixels blur them.
 */
function rounded(pointerRect: PointerRect | null | undefined) {
  if (pointerRect === null || pointerRect === undefined) {
    return pointerRect;
  }
  const round = (fraction: number) => Math.round(fraction * 100) / 100;
  return {
    x: round(pointerRect.x),
    y: round(pointerRect.y),
    width: round(pointerRect.width),
    height: round(pointerRect.height),
  };
}

it("points at the spot clicked, as an empty rectangle", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const pointAt = vi.spyOn(remoteSupportSession, "pointAt");
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Click a spot"
        hintTooltip={true}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const coords = {
    x: screen.left + screen.width / 4,
    y: screen.top + screen.height / 2,
  };

  // Exercise
  await userEvent.pointer([
    { keys: "[MouseLeft>]", coords },
    { keys: "[/MouseLeft]", coords },
  ]);

  // Verify
  expect(rounded(pointAt.mock.lastCall?.[0])).toEqual({
    x: 0.25,
    y: 0.5,
    width: 0,
    height: 0,
  });
});

it("points at the rectangle that the mouse draws", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const pointAt = vi.spyOn(remoteSupportSession, "pointAt");
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Click a spot"
        hintTooltip={true}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const at = (xFraction: number, yFraction: number) => ({
    x: screen.left + screen.width * xFraction,
    y: screen.top + screen.height * yFraction,
  });

  // Exercise
  await userEvent.pointer([
    { keys: "[MouseLeft>]", coords: at(0.25, 0.25) },
    { coords: at(0.5, 0.5) },
    { keys: "[/MouseLeft]", coords: at(0.75, 0.5) },
  ]);

  // Verify
  expect(rounded(pointAt.mock.lastCall?.[0])).toEqual({
    x: 0.25,
    y: 0.25,
    width: 0.5,
    height: 0.25,
  });
});

it("shows the rectangle as the mouse draws it", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Click a spot"
        hintTooltip={true}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();

  // Exercise
  await userEvent.pointer([
    {
      keys: "[MouseLeft>]",
      coords: { x: screen.left + 10, y: screen.top + 10 },
    },
    { coords: { x: screen.left + 110, y: screen.top + 60 } },
  ]);

  // Verify
  await vi.waitFor(() =>
    expect(container.querySelector(".drawn-rect")).not.toBeNull(),
  );
});

/**
 * A finger's touch, move or lift at a point of the page. The first finger takes
 * the mouse's pointer, the second another one.
 */
function finger(
  type: string,
  clientX: number,
  clientY: number,
  pointerId = 1,
): PointerEvent {
  return new PointerEvent(type, {
    clientX,
    clientY,
    pointerId,
    pointerType: "touch",
    bubbles: true,
  });
}

/** Waits past the long press. */
function holdStill(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 600));
}

/** The width of `element` at each frame drawn for `milliseconds`. */
function widthsOverFrames(
  element: Element,
  milliseconds: number,
): Promise<number[]> {
  return new Promise((resolve) => {
    const widths: number[] = [];
    const startedAt = performance.now();
    const measure = () => {
      widths.push(element.getBoundingClientRect().width);
      if (performance.now() - startedAt < milliseconds) {
        requestAnimationFrame(measure);
      } else {
        resolve(widths);
      }
    };
    requestAnimationFrame(measure);
  });
}

it("points at nothing when a finger taps once", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const pointAt = vi.spyOn(remoteSupportSession, "pointAt");
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Hold a spot"
        hintTooltip={false}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const stage = container.querySelector(".stage")!;
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const x = screen.left + screen.width / 2;
  const y = screen.top + screen.height / 4;

  // Exercise
  stage.dispatchEvent(finger("pointerdown", x, y));
  stage.dispatchEvent(finger("pointerup", x, y));
  await holdStill();

  // Verify
  expect(pointAt).not.toHaveBeenCalled();
});

it("points at the spot that a finger holds, as an empty rectangle", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const pointAt = vi.spyOn(remoteSupportSession, "pointAt");
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Hold a spot"
        hintTooltip={false}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const stage = container.querySelector(".stage")!;
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const x = screen.left + screen.width / 2;
  const y = screen.top + screen.height / 4;

  // Exercise
  stage.dispatchEvent(finger("pointerdown", x, y));
  await holdStill();
  stage.dispatchEvent(finger("pointerup", x, y));

  // Verify
  expect(rounded(pointAt.mock.lastCall?.[0])).toEqual({
    x: 0.5,
    y: 0.25,
    width: 0,
    height: 0,
  });
});

it("points at nothing when a pen taps once, as a finger does", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const pointAt = vi.spyOn(remoteSupportSession, "pointAt");
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Hold a spot"
        hintTooltip={false}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const stage = container.querySelector(".stage")!;
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const pen = (type: string) =>
    new PointerEvent(type, {
      clientX: screen.left + screen.width / 2,
      clientY: screen.top + screen.height / 4,
      pointerId: 1,
      pointerType: "pen",
      bubbles: true,
    });

  // Exercise
  stage.dispatchEvent(pen("pointerdown"));
  stage.dispatchEvent(pen("pointerup"));
  await holdStill();

  // Verify
  expect(pointAt).not.toHaveBeenCalled();
});

it("shows the small square as soon as a finger is held still", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Hold a spot"
        hintTooltip={false}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const stage = container.querySelector(".stage")!;
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();

  // Exercise
  stage.dispatchEvent(finger("pointerdown", screen.left + 40, screen.top + 40));

  // Verify
  await vi.waitFor(() =>
    expect(container.querySelector(".drawn-rect")).not.toBeNull(),
  );
});

it("points at the rectangle that a finger draws once held still", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const pointAt = vi.spyOn(remoteSupportSession, "pointAt");
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Hold a spot"
        hintTooltip={false}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const stage = container.querySelector(".stage")!;
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const at = (xFraction: number, yFraction: number) =>
    [
      screen.left + screen.width * xFraction,
      screen.top + screen.height * yFraction,
    ] as const;

  // Exercise
  stage.dispatchEvent(finger("pointerdown", ...at(0.25, 0.25)));
  await holdStill();
  stage.dispatchEvent(finger("pointermove", ...at(0.5, 0.5)));
  stage.dispatchEvent(finger("pointerup", ...at(0.75, 0.5)));

  // Verify
  expect(rounded(pointAt.mock.lastCall?.[0])).toEqual({
    x: 0.25,
    y: 0.25,
    width: 0.5,
    height: 0.25,
  });
});

it("points at nothing when a finger drags at once, which moves the screen", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const pointAt = vi.spyOn(remoteSupportSession, "pointAt");
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Hold a spot"
        hintTooltip={false}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const stage = container.querySelector(".stage")!;
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const at = (xFraction: number, yFraction: number) =>
    [
      screen.left + screen.width * xFraction,
      screen.top + screen.height * yFraction,
    ] as const;

  // Exercise
  stage.dispatchEvent(finger("pointerdown", ...at(0.25, 0.25)));
  stage.dispatchEvent(finger("pointermove", ...at(0.5, 0.5)));
  await holdStill();
  stage.dispatchEvent(finger("pointerup", ...at(0.5, 0.5)));

  // Verify
  expect(pointAt).not.toHaveBeenCalled();
});

it("zooms in where a finger taps twice", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Hold a spot"
        hintTooltip={false}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const stage = container.querySelector(".stage")!;
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const x = screen.left + screen.width / 2;
  const y = screen.top + screen.height / 2;

  // Exercise
  stage.dispatchEvent(finger("pointerdown", x, y));
  stage.dispatchEvent(finger("pointerup", x, y));
  stage.dispatchEvent(finger("pointerdown", x, y));
  stage.dispatchEvent(finger("pointerup", x, y));

  // Verify
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeCloseTo(screen.width * 2.5, 0);
});

it("zooms out to the whole screen when a finger taps twice on a zoomed one", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Hold a spot"
        hintTooltip={false}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const stage = container.querySelector(".stage")!;
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const x = screen.left + screen.width / 2;
  const y = screen.top + screen.height / 2;
  stage.dispatchEvent(finger("pointerdown", x, y));
  stage.dispatchEvent(finger("pointerup", x, y));
  stage.dispatchEvent(finger("pointerdown", x, y));
  stage.dispatchEvent(finger("pointerup", x, y));
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(screen.width);
  // Far enough from the first double tap not to make a third tap of it.
  await holdStill();

  // Exercise
  stage.dispatchEvent(finger("pointerdown", x, y));
  stage.dispatchEvent(finger("pointerup", x, y));
  stage.dispatchEvent(finger("pointerdown", x, y));
  stage.dispatchEvent(finger("pointerup", x, y));

  // Verify
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeCloseTo(screen.width, 0);
});

it("zooms as two fingers spread", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Hold a spot"
        hintTooltip={false}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const stage = container.querySelector(".stage")!;
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const y = screen.top + screen.height / 2;
  const centreX = screen.left + screen.width / 2;

  // Exercise
  stage.dispatchEvent(finger("pointerdown", centreX - 20, y, 1));
  stage.dispatchEvent(finger("pointerdown", centreX + 20, y, 2));
  stage.dispatchEvent(finger("pointermove", centreX - 40, y, 1));
  stage.dispatchEvent(finger("pointermove", centreX + 40, y, 2));

  // Verify
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeCloseTo(screen.width * 2, 0);
});

it("zooms in gradually where a finger taps twice", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Hold a spot"
        hintTooltip={false}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const stage = container.querySelector(".stage")!;
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const x = screen.left + screen.width / 2;
  const y = screen.top + screen.height / 2;

  // Exercise
  stage.dispatchEvent(finger("pointerdown", x, y));
  stage.dispatchEvent(finger("pointerup", x, y));
  stage.dispatchEvent(finger("pointerdown", x, y));
  stage.dispatchEvent(finger("pointerup", x, y));
  const widths = await widthsOverFrames(screenElement, 400);

  // Verify
  expect(
    widths.some(
      (width) => width > screen.width + 1 && width < screen.width * 2.5 - 1,
    ),
  ).toBe(true);
});

it("zooms in at once where a finger taps twice, for a helper who asked for less motion", async () => {
  // Setup SUT
  await emulateReducedMotion();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Hold a spot"
        hintTooltip={false}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const stage = container.querySelector(".stage")!;
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const x = screen.left + screen.width / 2;
  const y = screen.top + screen.height / 2;

  // Exercise
  stage.dispatchEvent(finger("pointerdown", x, y));
  stage.dispatchEvent(finger("pointerup", x, y));
  stage.dispatchEvent(finger("pointerdown", x, y));
  stage.dispatchEvent(finger("pointerup", x, y));
  const widths = await widthsOverFrames(screenElement, 400);

  // Verify
  expect(
    widths.filter(
      (width) => width > screen.width + 1 && width < screen.width * 2.5 - 1,
    ),
  ).toEqual([]);
  expect(widths.at(-1)).toBeCloseTo(screen.width * 2.5, 0);
});

it("stops zooming where the screen is when a finger touches it during the zoom", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const { container } = await render(
    <div style={{ display: "flex", width: 360, height: 300 }}>
      <ScreenView
        remoteSupportSession={remoteSupportSession}
        hint="Hold a spot"
        hintTooltip={false}
        onVideoSize={() => undefined}
      />
    </div>,
  );
  const stage = container.querySelector(".stage")!;
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const x = screen.left + screen.width / 2;
  const y = screen.top + screen.height / 2;

  // Exercise
  stage.dispatchEvent(finger("pointerdown", x, y));
  stage.dispatchEvent(finger("pointerup", x, y));
  stage.dispatchEvent(finger("pointerdown", x, y));
  stage.dispatchEvent(finger("pointerup", x, y));
  await expect
    .poll(() => screenElement.getBoundingClientRect().width, { interval: 1 })
    .toBeGreaterThan(screen.width + 1);
  stage.dispatchEvent(finger("pointerdown", x, y));
  const touchedWidth = screenElement.getBoundingClientRect().width;
  await new Promise((resolve) => setTimeout(resolve, 300));

  // Verify
  expect(screenElement.getBoundingClientRect().width).toBeCloseTo(
    touchedWidth,
    0,
  );
});
