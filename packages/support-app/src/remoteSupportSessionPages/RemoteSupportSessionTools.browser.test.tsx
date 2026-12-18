import "../supportApp.css";
import { expect, it } from "vitest";
import { render } from "vitest-browser-react";
import { page } from "vitest/browser";
import RemoteSupportSession from "../remoteSupportSession/RemoteSupportSession.ts";
import FakeDesktopApp from "../testing/FakeDesktopApp.ts";
import RemoteSupportSessionTools from "./RemoteSupportSessionTools.tsx";

it("shows the microphone off, and disabled with its reason, when the helper called without one", async () => {
  // Setup SUT
  const remoteSupportSession = new RemoteSupportSession({
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    signaling: new FakeDesktopApp().signaling,
    microphone: null,
    iceServers: [],
  });

  // Exercise
  await render(
    <RemoteSupportSessionTools
      remoteSupportSession={remoteSupportSession}
      remoteSupportSessionState={remoteSupportSession.state}
      layout="bar"
    />,
  );

  // Verify
  const microphoneButton = page.getByRole("button", { name: "Microphone" });
  await expect.element(microphoneButton).toBeDisabled();
  await expect
    .element(microphoneButton)
    .toHaveAttribute("aria-pressed", "false");
  await expect
    .element(microphoneButton)
    .toHaveAccessibleDescription("You called without a microphone");
});
