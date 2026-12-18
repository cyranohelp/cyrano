import { onTestFinished } from "vitest";
import { cdp } from "vitest/browser";

/**
 * Makes the page match `(prefers-reduced-motion: reduce)` until the test
 * finishes, as for a helper who asked their system for less motion.
 */
export default async function emulateReducedMotion(): Promise<void> {
  await cdp().send("Emulation.setEmulatedMedia", {
    features: [{ name: "prefers-reduced-motion", value: "reduce" }],
  });
  onTestFinished(async () => {
    await cdp().send("Emulation.setEmulatedMedia", { features: [] });
  });
}
