import "../supportApp.css";
import { expect, it } from "vitest";
import { render } from "vitest-browser-react";
import { userEvent } from "vitest/browser";
import FloatingToolbar from "./FloatingToolbar.tsx";

it("moves where the helper drags it", async () => {
  // Setup SUT
  const { container } = await render(
    <div
      className="remote-support-session"
      style={{ marginLeft: 40, width: 360, height: 400 }}
    >
      <FloatingToolbar
        label="Remote support with Rosa"
        moveLabel="Move"
        orientation="horizontal"
        centre={{ x: 180, y: 350 }}
      >
        <span>Rosa</span>
      </FloatingToolbar>
    </div>,
  );
  const toolbar = container.querySelector<HTMLElement>(".toolbar")!;
  const before = toolbar.getBoundingClientRect();

  // Exercise
  await userEvent.pointer([
    {
      keys: "[MouseLeft>]",
      coords: { x: before.left + 12, y: before.top + before.height / 2 },
    },
    { coords: { x: before.left - 8, y: before.top + before.height / 2 - 200 } },
    { keys: "[/MouseLeft]" },
  ]);

  // Verify
  await expect
    .poll(() => toolbar.getBoundingClientRect().top)
    .toBeCloseTo(before.top - 200, 0);
});

it("stays within the window however far the helper drags it", async () => {
  // Setup SUT
  const { container } = await render(
    <div
      className="remote-support-session"
      style={{ marginLeft: 40, width: 360, height: 400 }}
    >
      <FloatingToolbar
        label="Remote support with Rosa"
        moveLabel="Move"
        orientation="horizontal"
        centre={{ x: 180, y: 350 }}
      >
        <span>Rosa</span>
      </FloatingToolbar>
    </div>,
  );
  const toolbar = container.querySelector<HTMLElement>(".toolbar")!;
  const window = container.querySelector(".remote-support-session")!;
  const before = toolbar.getBoundingClientRect();

  // Exercise
  await userEvent.pointer([
    {
      keys: "[MouseLeft>]",
      coords: { x: before.left + 12, y: before.top + before.height / 2 },
    },
    { coords: { x: 0, y: before.top + before.height / 2 } },
    { keys: "[/MouseLeft]" },
  ]);

  // Verify
  await expect
    .poll(() => toolbar.getBoundingClientRect().left)
    .toBeCloseTo(window.getBoundingClientRect().left, 0);
});
