import { expect, it, vi } from "vitest";
import { render } from "vitest-browser-react";
import { page } from "vitest/browser";
import SaveKeyPage from "./SaveKeyPage.tsx";

it("asks to check the password manager once the key is saved", async () => {
  // Setup SUT
  await render(
    <SaveKeyPage
      receivedSupportKey={{
        supportKeyText:
          "CyranoKey_0000000000000000000000000000000000000000000000000000",
        userName: "Rosa",
        userPhoto: null,
      }}
      onSaved={vi.fn()}
    />,
  );

  // Exercise
  await page
    .getByRole("button", { name: "Save in the password manager" })
    .click();

  // Verify
  await expect
    .element(page.getByRole("status"))
    .toHaveTextContent(
      "Check that your password manager saved it. If it did not offer to, copy the key and save it yourself, with the name above.",
    );
});

it("saves the key under the name that the user gave themself", async () => {
  // Setup SUT
  await render(
    <SaveKeyPage
      receivedSupportKey={{
        supportKeyText:
          "CyranoKey_0000000000000000000000000000000000000000000000000000",
        userName: "Rosa",
        userPhoto: null,
      }}
      onSaved={vi.fn()}
    />,
  );

  // Exercise and verify
  await expect.element(page.getByLabelText("Person")).toHaveValue("Rosa");
});

it("goes on once the key is saved", async () => {
  // Setup SUT
  const onSaved = vi.fn();
  await render(
    <SaveKeyPage
      receivedSupportKey={{
        supportKeyText:
          "CyranoKey_0000000000000000000000000000000000000000000000000000",
        userName: "Rosa",
        userPhoto: null,
      }}
      onSaved={onSaved}
    />,
  );
  await page
    .getByRole("button", { name: "Save in the password manager" })
    .click();

  // Exercise
  await page.getByRole("button", { name: "Next" }).click();

  // Verify
  expect(onSaved).toHaveBeenCalled();
});

it("tells the helper to open the support app when the person asks for help", async () => {
  // Exercise
  await render(
    <SaveKeyPage
      receivedSupportKey={{
        supportKeyText:
          "CyranoKey_0000000000000000000000000000000000000000000000000000",
        userName: "Rosa",
        userPhoto: null,
      }}
      onSaved={vi.fn()}
    />,
  );

  // Verify
  await expect
    .element(
      page.getByText(
        "When they ask you for help, on the phone or in person, open this page.",
      ),
    )
    .toBeVisible();
});
