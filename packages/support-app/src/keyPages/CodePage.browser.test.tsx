import { expect, it, vi } from "vitest";
import { render } from "vitest-browser-react";
import { page, userEvent } from "vitest/browser";
import PairingFailure from "../pairing/PairingFailure.ts";
import CodePage from "./CodePage.tsx";

it("groups the code's nine digits in threes", async () => {
  // Setup SUT
  await render(
    <CodePage
      receiveSupportKey={vi.fn()}
      onReceived={vi.fn()}
      onBack={vi.fn()}
    />,
  );

  // Exercise
  await page.getByLabelText("The code").fill("4827019350");

  // Verify
  await expect
    .element(page.getByLabelText("The code"))
    .toHaveValue("482 701 935");
});

it("passes on the support key that the code gives", async () => {
  // Setup SUT
  const onReceived = vi.fn();
  await render(
    <CodePage
      receiveSupportKey={() =>
        Promise.resolve({
          supportKeyText: "CyranoKey_received",
          userName: "Rosa",
          userPhoto: null,
        })
      }
      onReceived={onReceived}
      onBack={vi.fn()}
    />,
  );

  // Exercise
  await page.getByLabelText("The code").fill("482701935");
  await page.getByRole("button", { name: "Next" }).click();

  // Verify
  await vi.waitFor(() =>
    expect(onReceived).toHaveBeenCalledWith({
      supportKeyText: "CyranoKey_received",
      userName: "Rosa",
      userPhoto: null,
    }),
  );
});

it("says the code is wrong when the desktop app's code does not match it", async () => {
  // Setup SUT
  await render(
    <CodePage
      receiveSupportKey={() =>
        Promise.reject(new PairingFailure("wrongCode", "the box is not open"))
      }
      onReceived={vi.fn()}
      onBack={vi.fn()}
    />,
  );

  // Exercise
  await page.getByLabelText("The code").fill("482701935");
  await page.getByRole("button", { name: "Next" }).click();

  // Verify
  await expect
    .element(page.getByRole("alert"))
    .toHaveTextContent(
      "The code is not right. Ask the person you help to generate a new code, then type it here.",
    );
});

it("puts the focus in the code field when the page opens", async () => {
  // Exercise
  await render(
    <CodePage
      receiveSupportKey={vi.fn()}
      onReceived={vi.fn()}
      onBack={vi.fn()}
    />,
  );

  // Verify
  await expect.element(page.getByLabelText("The code")).toHaveFocus();
});

it("ignores Enter in the code while the support key is on its way", async () => {
  // Setup mocks
  const receiveSupportKey = vi.fn(() => new Promise<never>(() => undefined));

  // Setup SUT
  await render(
    <CodePage
      receiveSupportKey={receiveSupportKey}
      onReceived={vi.fn()}
      onBack={vi.fn()}
    />,
  );
  await page.getByLabelText("The code").fill("482701935");
  await page.getByRole("button", { name: "Next" }).click();
  await expect.element(page.getByRole("status")).toBeVisible();

  // Exercise
  await page.getByLabelText("The code").click();
  await userEvent.keyboard("{Enter}");

  // Verify
  expect(receiveSupportKey).toHaveBeenCalledTimes(1);
});

it("says where the code is, with the desktop app's labels in bold", async () => {
  // Exercise
  await render(
    <CodePage
      receiveSupportKey={vi.fn()}
      onReceived={vi.fn()}
      onBack={vi.fn()}
    />,
  );

  // Verify
  const labels = [...document.querySelectorAll(".instructions strong")].map(
    (label) => label.textContent,
  );
  expect(labels).toEqual(["Remote support", "Add a helper", "Generate code"]);
});
