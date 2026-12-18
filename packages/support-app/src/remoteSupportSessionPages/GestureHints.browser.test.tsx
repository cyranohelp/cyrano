import "../supportApp.css";
import { expect, it } from "vitest";
import { render } from "vitest-browser-react";
import { page } from "vitest/browser";
import emulateCoarsePointer from "../testing/emulateCoarsePointer.ts";
import GestureHints from "./GestureHints.tsx";

it("shows the gesture hints on a phone in portrait", async () => {
  // Setup SUT
  localStorage.clear();
  await page.viewport(390, 844);
  await emulateCoarsePointer();

  // Exercise
  await render(<GestureHints />);

  // Verify
  await expect
    .element(page.getByRole("button", { name: "Close the hints" }))
    .toBeVisible();
});

it("hides the gesture hints on a phone in landscape", async () => {
  // Setup SUT
  localStorage.clear();
  await page.viewport(844, 390);
  await emulateCoarsePointer();

  // Exercise
  const { container } = await render(<GestureHints />);

  // Verify
  await expect
    .element(container.querySelector<HTMLElement>(".gesture-hints"))
    .not.toBeVisible();
});

it("hides the gesture hints where the main pointer is a mouse", async () => {
  // Setup SUT
  localStorage.clear();
  await page.viewport(390, 844);

  // Exercise
  const { container } = await render(<GestureHints />);

  // Verify
  await expect
    .element(container.querySelector<HTMLElement>(".gesture-hints"))
    .not.toBeVisible();
});

it("keeps the gesture hints closed once the helper closes them", async () => {
  // Setup SUT
  localStorage.clear();
  await page.viewport(390, 844);
  await emulateCoarsePointer();
  const { unmount } = await render(<GestureHints />);

  // Exercise
  await page.getByRole("button", { name: "Close the hints" }).click();
  await unmount();
  const { container } = await render(<GestureHints />);

  // Verify
  expect(container.querySelector(".gesture-hints")).toBeNull();
});
