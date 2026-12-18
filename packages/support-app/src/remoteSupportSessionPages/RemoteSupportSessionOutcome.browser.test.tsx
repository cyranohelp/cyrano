import { expect, it, vi } from "vitest";
import { render } from "vitest-browser-react";
import { page } from "vitest/browser";
import RemoteSupportSessionOutcome from "./RemoteSupportSessionOutcome.tsx";

it.each([
  { phase: "declined", title: "Rosa cannot answer right now" },
  { phase: "notAnswered", title: "Rosa did not answer" },
  { phase: "unreachable", title: "Rosa’s computer is not responding" },
  { phase: "busy", title: "Rosa is using Cyrano right now" },
] as const)(
  "says how a helper call ended $phase without a remote support session",
  async ({ phase, title }) => {
    // Exercise
    await render(
      <RemoteSupportSessionOutcome
        phase={phase}
        name="Rosa"
        onBack={vi.fn()}
      />,
    );

    // Verify
    await expect
      .element(page.getByRole("heading", { name: title }))
      .toBeVisible();
  },
);

it("goes back to the room from the outcome of a helper call", async () => {
  // Setup mocks
  const onBack = vi.fn();

  // Setup SUT
  await render(
    <RemoteSupportSessionOutcome
      phase="declined"
      name="Rosa"
      onBack={onBack}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Back" }).click();

  // Verify
  expect(onBack).toHaveBeenCalled();
});
