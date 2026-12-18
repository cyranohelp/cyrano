import { expect, it, vi } from "vitest";
import { render } from "vitest-browser-react";
import { page } from "vitest/browser";
import toneMicrophone from "../testing/toneMicrophone.ts";
import RoomPage from "./RoomPage.tsx";

it("shows the user's photo while the helper waits to call them", async () => {
  // Setup SUT
  const photoUrl = URL.createObjectURL(
    new Blob([new Uint8Array([0xff, 0xd8])], { type: "image/jpeg" }),
  );

  // Exercise
  const screen = await render(
    <RoomPage
      userProfile={{ name: "Rosa", photoUrl }}
      roomState={{
        connectionState: "connected",
        userProfile: { name: "Rosa", photoUrl },
      }}
      openMicrophone={vi.fn()}
      onCall={vi.fn()}
      onHelpAnother={vi.fn()}
    />,
  );

  // Verify
  expect(screen.container.querySelector("img")?.getAttribute("src")).toBe(
    photoUrl,
  );
});

it("disables calling the user while the relay server is out of reach", async () => {
  // Exercise
  await render(
    <RoomPage
      userProfile={{ name: "Rosa", photoUrl: null }}
      roomState={{
        connectionState: "offline",
        userProfile: { name: "Rosa", photoUrl: null },
      }}
      openMicrophone={vi.fn()}
      onCall={vi.fn()}
      onHelpAnother={vi.fn()}
    />,
  );

  // Verify
  await expect
    .element(page.getByRole("button", { name: "Call Rosa" }))
    .toBeDisabled();
});

it("calls the user with the helper's microphone", async () => {
  // Setup mocks
  const microphone = toneMicrophone();
  const onCall = vi.fn();

  // Setup SUT
  await render(
    <RoomPage
      userProfile={{ name: "Rosa", photoUrl: null }}
      roomState={{
        connectionState: "connected",
        userProfile: { name: "Rosa", photoUrl: null },
      }}
      openMicrophone={() => Promise.resolve(microphone)}
      onCall={onCall}
      onHelpAnother={vi.fn()}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Call Rosa" }).click();

  // Verify
  await vi.waitFor(() => expect(onCall).toHaveBeenCalledWith(microphone));
});

it("calls the user without a microphone at once when the device has none", async () => {
  // Setup mocks
  const onCall = vi.fn();

  // Setup SUT
  await render(
    <RoomPage
      userProfile={{ name: "Rosa", photoUrl: null }}
      roomState={{
        connectionState: "connected",
        userProfile: { name: "Rosa", photoUrl: null },
      }}
      openMicrophone={() =>
        Promise.reject(new DOMException("No microphone.", "NotFoundError"))
      }
      onCall={onCall}
      onHelpAnother={vi.fn()}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Call Rosa" }).click();

  // Verify
  await vi.waitFor(() => expect(onCall).toHaveBeenCalledWith(null));
});

it("asks the helper to allow the microphone when they refused it", async () => {
  // Setup SUT
  await render(
    <RoomPage
      userProfile={{ name: "Rosa", photoUrl: null }}
      roomState={{
        connectionState: "connected",
        userProfile: { name: "Rosa", photoUrl: null },
      }}
      openMicrophone={() =>
        Promise.reject(new DOMException("Refused.", "NotAllowedError"))
      }
      onCall={vi.fn()}
      onHelpAnother={vi.fn()}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Call Rosa" }).click();

  // Verify
  await expect
    .element(page.getByText(/allow it in the site’s settings/))
    .toBeVisible();
});

it("does not call the user when the helper refused the microphone", async () => {
  // Setup mocks
  const onCall = vi.fn();

  // Setup SUT
  await render(
    <RoomPage
      userProfile={{ name: "Rosa", photoUrl: null }}
      roomState={{
        connectionState: "connected",
        userProfile: { name: "Rosa", photoUrl: null },
      }}
      openMicrophone={() =>
        Promise.reject(new DOMException("Refused.", "NotAllowedError"))
      }
      onCall={onCall}
      onHelpAnother={vi.fn()}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Call Rosa" }).click();

  // Verify
  await expect
    .element(page.getByRole("button", { name: "Call without a microphone" }))
    .toBeVisible();
  expect(onCall).not.toHaveBeenCalled();
});

it("calls the user without a microphone when the helper who refused it chooses to", async () => {
  // Setup mocks
  const onCall = vi.fn();

  // Setup SUT
  await render(
    <RoomPage
      userProfile={{ name: "Rosa", photoUrl: null }}
      roomState={{
        connectionState: "connected",
        userProfile: { name: "Rosa", photoUrl: null },
      }}
      openMicrophone={() =>
        Promise.reject(new DOMException("Refused.", "NotAllowedError"))
      }
      onCall={onCall}
      onHelpAnother={vi.fn()}
    />,
  );
  await page.getByRole("button", { name: "Call Rosa" }).click();

  // Exercise
  await page.getByRole("button", { name: "Call without a microphone" }).click();

  // Verify
  expect(onCall).toHaveBeenCalledWith(null);
});

it("asks for the microphone again when the helper who refused it calls again", async () => {
  // Setup mocks
  const microphone = toneMicrophone();
  const openMicrophone = vi
    .fn<() => Promise<MediaStream>>()
    .mockRejectedValueOnce(new DOMException("Refused.", "NotAllowedError"))
    .mockResolvedValueOnce(microphone);
  const onCall = vi.fn();

  // Setup SUT
  await render(
    <RoomPage
      userProfile={{ name: "Rosa", photoUrl: null }}
      roomState={{
        connectionState: "connected",
        userProfile: { name: "Rosa", photoUrl: null },
      }}
      openMicrophone={openMicrophone}
      onCall={onCall}
      onHelpAnother={vi.fn()}
    />,
  );
  await page.getByRole("button", { name: "Call Rosa" }).click();
  await expect
    .element(page.getByRole("button", { name: "Call without a microphone" }))
    .toBeVisible();

  // Exercise
  await page.getByRole("button", { name: "Call Rosa" }).click();

  // Verify
  await vi.waitFor(() => expect(onCall).toHaveBeenCalledWith(microphone));
});
