import { expect, it, vi } from "vitest";
import { render } from "vitest-browser-react";
import { page } from "vitest/browser";
import CallingPage from "./CallingPage.tsx";

it("says that it calls the user's computer until the helper call rings", async () => {
  // Exercise
  await render(
    <CallingPage
      userProfile={{ name: "Rosa", photoUrl: null }}
      ringing={false}
      onHangUp={vi.fn()}
    />,
  );

  // Verify
  await expect
    .element(page.getByRole("status"))
    .toHaveTextContent("Calling Rosa’s computer…");
});

it("says that the helper call rings on the user's computer once it rings", async () => {
  // Exercise
  await render(
    <CallingPage
      userProfile={{ name: "Rosa", photoUrl: null }}
      ringing={true}
      onHangUp={vi.fn()}
    />,
  );

  // Verify
  await expect
    .element(page.getByRole("status"))
    .toHaveTextContent("Ringing on Rosa’s computer");
});

it("hangs up when the helper cancels the helper call", async () => {
  // Setup mocks
  const onHangUp = vi.fn();

  // Setup SUT
  await render(
    <CallingPage
      userProfile={{ name: "Rosa", photoUrl: null }}
      ringing={true}
      onHangUp={onHangUp}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Cancel" }).click();

  // Verify
  expect(onHangUp).toHaveBeenCalled();
});
