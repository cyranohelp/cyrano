import { expect, it, vi } from "vitest";
import { render } from "vitest-browser-react";
import { page } from "vitest/browser";
import { SupportKey } from "../generated/support-wasm/cyrano_support_wasm.js";
import UnlockPage from "./UnlockPage.tsx";

it("says that a text that is not a support key is not a Cyrano key", async () => {
  // Setup SUT
  await render(
    <UnlockPage
      initialName="Rosa"
      onUnlocked={vi.fn()}
      onBack={vi.fn()}
      onRemove={vi.fn()}
    />,
  );

  // Exercise
  await page.getByLabelText("Key").fill("CyranoKey_too-short");
  await page.getByRole("button", { name: "Unlock" }).click();

  // Verify
  await expect
    .element(page.getByRole("alert"))
    .toHaveTextContent(
      "This is not a Cyrano key. Check that you copied all of it: it starts with CyranoKey_.",
    );
});

it("unlocks with the support key under the chosen name", async () => {
  // Setup SUT
  const onUnlocked = vi.fn();
  await render(
    <UnlockPage
      initialName="Rosa"
      onUnlocked={onUnlocked}
      onBack={vi.fn()}
      onRemove={vi.fn()}
    />,
  );
  const supportKeyText = SupportKey.generate().toText();

  // Exercise
  await page.getByLabelText("Key").fill(supportKeyText);
  await page.getByRole("button", { name: "Unlock" }).click();

  // Verify
  expect(onUnlocked).toHaveBeenCalledWith("Rosa", expect.any(SupportKey));
});

it("asks before removing the saved name, saying that the key stays in the password manager", async () => {
  // Setup SUT
  const onRemove = vi.fn();
  await render(
    <UnlockPage
      initialName="Rosa"
      onUnlocked={vi.fn()}
      onBack={vi.fn()}
      onRemove={onRemove}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Remove from the list" }).click();

  // Verify
  await expect
    .element(page.getByRole("status"))
    .toHaveTextContent(
      "Remove Rosa from the list?This browser forgets Rosa’s name and photo. The key stays in your password manager: to help Rosa again, choose “I already have a key”.",
    );
  expect(onRemove).not.toHaveBeenCalled();
});

it("removes the saved name once the helper confirms", async () => {
  // Setup SUT
  const onRemove = vi.fn();
  await render(
    <UnlockPage
      initialName="Rosa"
      onUnlocked={vi.fn()}
      onBack={vi.fn()}
      onRemove={onRemove}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Remove from the list" }).click();
  await page.getByRole("button", { name: "Remove", exact: true }).click();

  // Verify
  expect(onRemove).toHaveBeenCalledWith("Rosa");
});

it("keeps the saved name when the helper cancels the removal", async () => {
  // Setup SUT
  const onRemove = vi.fn();
  await render(
    <UnlockPage
      initialName="Rosa"
      onUnlocked={vi.fn()}
      onBack={vi.fn()}
      onRemove={onRemove}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Remove from the list" }).click();
  await page.getByRole("button", { name: "Cancel" }).click();

  // Verify
  await expect
    .element(page.getByRole("button", { name: "Remove from the list" }))
    .toHaveFocus();
  expect(onRemove).not.toHaveBeenCalled();
});

it("puts the focus on Cancel when it asks before removing the saved name", async () => {
  // Setup SUT
  await render(
    <UnlockPage
      initialName="Rosa"
      onUnlocked={vi.fn()}
      onBack={vi.fn()}
      onRemove={vi.fn()}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Remove from the list" }).click();

  // Verify
  await expect
    .element(page.getByRole("button", { name: "Cancel" }))
    .toHaveFocus();
});

it("offers no removal when the helper chose no saved name", async () => {
  // Exercise
  await render(
    <UnlockPage
      initialName={null}
      onUnlocked={vi.fn()}
      onBack={vi.fn()}
      onRemove={vi.fn()}
    />,
  );

  // Verify
  await expect
    .element(page.getByRole("button", { name: "Remove from the list" }))
    .not.toBeInTheDocument();
});
