import "../supportApp.css";
import { expect, it, vi } from "vitest";
import { render } from "vitest-browser-react";
import { page, userEvent } from "vitest/browser";
import type PointerRect from "../remoteSupportSession/PointerRect.ts";
import RemoteSupportSession from "../remoteSupportSession/RemoteSupportSession.ts";
import emulateCoarsePointer from "../testing/emulateCoarsePointer.ts";
import FakeDesktopApp from "../testing/FakeDesktopApp.ts";
import toneMicrophone from "../testing/toneMicrophone.ts";
import RemoteSupportSessionPage from "./RemoteSupportSessionPage.tsx";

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

it.each([
  { layout: "bar", width: 390, height: 844 },
  { layout: "floating toolbar", width: 1280, height: 800 },
])(
  "gives the stage of the user's screen a height in the $layout layout",
  async ({ width, height }) => {
    // Setup SUT
    await page.viewport(width, height);
    const remoteSupportSession = new RemoteSupportSession({
      remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
      signaling: new FakeDesktopApp().signaling,
      microphone: toneMicrophone(),
      iceServers: [],
    });

    // Exercise
    const { container } = await render(
      <RemoteSupportSessionPage
        remoteSupportSession={remoteSupportSession}
        remoteSupportSessionState={remoteSupportSession.state}
        userProfile={{ name: "Rosa", photoUrl: null }}
      />,
    );

    // Verify
    const stage = container.querySelector(".stage")!;
    expect(stage.getBoundingClientRect().height).toBeGreaterThan(0);
  },
);

it.each([
  { layout: "bar", width: 390, height: 844 },
  { layout: "floating toolbar", width: 1280, height: 800 },
])(
  "shows the user's muted microphone beside their name in the $layout layout",
  async ({ width, height }) => {
    // Setup SUT
    await page.viewport(width, height);
    const remoteSupportSession = new RemoteSupportSession({
      remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
      signaling: new FakeDesktopApp().signaling,
      microphone: toneMicrophone(),
      iceServers: [],
    });

    // Exercise
    await render(
      <RemoteSupportSessionPage
        remoteSupportSession={remoteSupportSession}
        remoteSupportSessionState={{
          ...remoteSupportSession.state,
          userMicrophoneOn: false,
        }}
        userProfile={{ name: "Rosa", photoUrl: null }}
      />,
    );

    // Verify
    await expect
      .element(page.getByRole("img", { name: "Rosa’s microphone is off" }))
      .toBeVisible();
  },
);

it("shows the bar layout where the main pointer is a finger, however wide the screen", async () => {
  // Setup SUT
  await page.viewport(1280, 800);
  await emulateCoarsePointer();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  const { container } = await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      remoteSupportSessionState={remoteSupportSession.state}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );

  // Verify
  expect(container.querySelector(".remote-support-session-bar")).not.toBeNull();
});

it("shows the bar layout in a window too narrow for the floating toolbar", async () => {
  // Setup SUT
  await page.viewport(500, 800);
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  const { container } = await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      remoteSupportSessionState={remoteSupportSession.state}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );

  // Verify
  expect(container.querySelector(".remote-support-session-bar")).not.toBeNull();
});

it("puts the tools under the user's screen on a phone in portrait", async () => {
  // Setup SUT
  await page.viewport(390, 844);
  await emulateCoarsePointer();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  const { container } = await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      remoteSupportSessionState={remoteSupportSession.state}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );

  // Verify
  const stage = container.querySelector(".stage")!.getBoundingClientRect();
  const tools = container
    .querySelector('[role="toolbar"]')!
    .getBoundingClientRect();
  expect(tools.top).toBeGreaterThanOrEqual(stage.bottom);
});

it("puts the tools at the right of the user's screen on a phone in landscape", async () => {
  // Setup SUT
  await page.viewport(844, 390);
  await emulateCoarsePointer();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  const { container } = await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      remoteSupportSessionState={remoteSupportSession.state}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );

  // Verify
  const stage = container.querySelector(".stage")!.getBoundingClientRect();
  const tools = container
    .querySelector('[role="toolbar"]')!
    .getBoundingClientRect();
  expect(tools.left).toBeGreaterThanOrEqual(stage.right);
});

it("gives the user's screen the whole height on a phone in landscape", async () => {
  // Setup SUT
  await page.viewport(844, 390);
  await emulateCoarsePointer();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  const { container } = await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      remoteSupportSessionState={remoteSupportSession.state}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );

  // Verify
  const stage = container.querySelector(".stage")!.getBoundingClientRect();
  expect(stage.height).toBe(390);
});

it("keeps the tools under the user's portrait and voice on a short phone in landscape", async () => {
  // Setup SUT
  await page.viewport(800, 260);
  await emulateCoarsePointer();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  const { container } = await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      remoteSupportSessionState={remoteSupportSession.state}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );

  // Verify: the tools overflow the bar that holds them upwards, so their
  // first button, not the bar, shows where they begin.
  const top = container
    .querySelector(".remote-support-session-top")!
    .getBoundingClientRect();
  const firstTool = container
    .querySelector('[role="toolbar"] button')!
    .getBoundingClientRect();
  expect(firstTool.top).toBeGreaterThanOrEqual(top.bottom);
});

it("puts the toolbar upright on the right of the user's screen in a wide window", async () => {
  // Setup SUT
  await page.viewport(1280, 600);
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  const { container } = await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      remoteSupportSessionState={remoteSupportSession.state}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );

  // Verify
  const toolbar = page.getByRole("complementary", {
    name: "Remote support with Rosa",
  });
  await expect.element(toolbar).toHaveClass("toolbar-vertical");
  const screen = container.querySelector(".screen")!;
  // The screen moves over to make room once the stage has its new size.
  await expect
    .poll(
      () =>
        toolbar.element().getBoundingClientRect().left -
        screen.getBoundingClientRect().right,
    )
    .toBeGreaterThan(0);
});

it("puts the toolbar across under the user's screen in a tall window", async () => {
  // Setup SUT
  await page.viewport(800, 700);
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  const { container } = await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      remoteSupportSessionState={remoteSupportSession.state}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );

  // Verify
  const toolbar = page.getByRole("complementary", {
    name: "Remote support with Rosa",
  });
  await expect.element(toolbar).toHaveClass("toolbar-horizontal");
  const screen = container.querySelector(".screen")!;
  // The screen moves up to make room once the stage has its new size.
  await expect
    .poll(
      () =>
        toolbar.element().getBoundingClientRect().top -
        screen.getBoundingClientRect().bottom,
    )
    .toBeGreaterThan(0);
});

it("points at the rectangle that a mouse draws where the main pointer is a finger", async () => {
  // Setup SUT
  await page.viewport(1000, 700);
  await emulateCoarsePointer();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const pointAt = vi.spyOn(remoteSupportSession, "pointAt");
  const { container } = await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      // Connected: while it connects, its notice covers the screen.
      remoteSupportSessionState={{
        ...remoteSupportSession.state,
        phase: "connected",
        connectedAt: Date.now(),
      }}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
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

it("points at the spot that a finger holds where the main pointer is a mouse", async () => {
  // Setup SUT
  await page.viewport(1280, 800);
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const pointAt = vi.spyOn(remoteSupportSession, "pointAt");
  const { container } = await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      // Connected: while it connects, its notice covers the screen.
      remoteSupportSessionState={{
        ...remoteSupportSession.state,
        phase: "connected",
        connectedAt: Date.now(),
      }}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const clientX = screen.left + screen.width / 2;
  const clientY = screen.top + screen.height / 2;
  // The element that a finger there touches.
  const touched = document.elementFromPoint(clientX, clientY)!;
  const finger = (type: string) =>
    new PointerEvent(type, {
      clientX,
      clientY,
      pointerId: 1,
      pointerType: "touch",
      bubbles: true,
    });

  // Exercise
  touched.dispatchEvent(finger("pointerdown"));
  // Past the long press.
  await new Promise((resolve) => setTimeout(resolve, 600));
  touched.dispatchEvent(finger("pointerup"));

  // Verify
  expect(rounded(pointAt.mock.lastCall?.[0])).toEqual({
    x: 0.5,
    y: 0.5,
    width: 0,
    height: 0,
  });
});

it("points at nothing when a finger taps once where the main pointer is a mouse", async () => {
  // Setup SUT
  await page.viewport(1280, 800);
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const pointAt = vi.spyOn(remoteSupportSession, "pointAt");
  const { container } = await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      // Connected: while it connects, its notice covers the screen.
      remoteSupportSessionState={{
        ...remoteSupportSession.state,
        phase: "connected",
        connectedAt: Date.now(),
      }}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );
  const screenElement = container.querySelector(".screen")!;
  // The stage takes its size once its layout is observed.
  await expect
    .poll(() => screenElement.getBoundingClientRect().width)
    .toBeGreaterThan(0);
  const screen = screenElement.getBoundingClientRect();
  const clientX = screen.left + screen.width / 2;
  const clientY = screen.top + screen.height / 2;
  // The element that a finger there touches.
  const touched = document.elementFromPoint(clientX, clientY)!;
  const finger = (type: string) =>
    new PointerEvent(type, {
      clientX,
      clientY,
      pointerId: 1,
      pointerType: "touch",
      bubbles: true,
    });

  // Exercise
  touched.dispatchEvent(finger("pointerdown"));
  touched.dispatchEvent(finger("pointerup"));
  // Past the long press, which a lifted finger no longer makes.
  await new Promise((resolve) => setTimeout(resolve, 600));

  // Verify
  expect(pointAt).not.toHaveBeenCalled();
});

it("describes the fingers' gestures to assistive technologies where the main pointer is a finger", async () => {
  // Setup SUT
  await page.viewport(390, 844);
  await emulateCoarsePointer();
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      remoteSupportSessionState={remoteSupportSession.state}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );

  // Verify
  await expect
    .element(page.getByRole("img", { name: /^Hold a spot/ }))
    .toBeInTheDocument();
});

it("keeps the browser's menu shut on a long press in the floating toolbar's layout", async () => {
  // Setup SUT
  await page.viewport(1280, 800);
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const { container } = await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      remoteSupportSessionState={remoteSupportSession.state}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );
  const contextMenuEvent = new MouseEvent("contextmenu", {
    bubbles: true,
    cancelable: true,
  });

  // Exercise
  container.querySelector(".stage")!.dispatchEvent(contextMenuEvent);

  // Verify
  expect(contextMenuEvent.defaultPrevented).toBe(true);
});

it("keeps the browser's menu shut on a long press in the bar layout", async () => {
  // Setup SUT
  await page.viewport(390, 844);
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });
  const { container } = await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      remoteSupportSessionState={remoteSupportSession.state}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );
  const contextMenuEvent = new MouseEvent("contextmenu", {
    bubbles: true,
    cancelable: true,
  });

  // Exercise
  container
    .querySelector(".remote-support-session-top")!
    .dispatchEvent(contextMenuEvent);

  // Verify
  expect(contextMenuEvent.defaultPrevented).toBe(true);
});

it("lets no long press select the text of a remote support session", async () => {
  // Setup SUT
  await page.viewport(1280, 800);
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: toneMicrophone(),
    iceServers: [],
  });

  // Exercise
  await render(
    <RemoteSupportSessionPage
      remoteSupportSession={remoteSupportSession}
      remoteSupportSessionState={remoteSupportSession.state}
      userProfile={{ name: "Rosa", photoUrl: null }}
    />,
  );

  // Verify
  const name = page.getByText("Rosa", { exact: true });
  await expect.element(name).toBeInTheDocument();
  expect(getComputedStyle(name.element()).userSelect).toBe("none");
});
