import { onTestFinished } from "vitest";
import { cdp } from "vitest/browser";

/**
 * Makes the page's main pointer a finger's until the test finishes, through
 * Chromium's touch emulation: `(pointer: coarse)` then matches, as on a phone,
 * while the events of a mouse still say they are a mouse's.
 */
export default async function emulateCoarsePointer(): Promise<void> {
  await cdp().send("Emulation.setTouchEmulationEnabled", {
    enabled: true,
    maxTouchPoints: 5,
  });
  onTestFinished(async () => {
    await cdp().send("Emulation.setTouchEmulationEnabled", { enabled: false });
  });
}
