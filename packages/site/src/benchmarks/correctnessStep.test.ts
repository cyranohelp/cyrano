import { expect, it } from "vitest";
import correctnessStep from "./correctnessStep.ts";

it.each([
  { share: 1, step: 4 },
  { share: 0.95, step: 4 },
  { share: 0.93, step: 3 },
  { share: 0.85, step: 2 },
  { share: 0.75, step: 1 },
  { share: 0.5, step: 0 },
])("gives the step $step to a share of $share", ({ share, step }) => {
  // Exercise and verify
  expect(correctnessStep(share)).toBe(step);
});
