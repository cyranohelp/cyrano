import { expect, it } from "vitest";
import turnAnswer from "./turnAnswer.ts";

it("a model whose case ended on an earlier screen has not reached a later one", () => {
  // Exercise
  const answer = turnAnswer(
    {
      model: "gpt-6.2-sol",
      played: true,
      passed: false,
      turns: [
        {
          guidance: { kind: "wait" },
          failure: "kind wait",
          offset_pixels: null,
          left_the_route: false,
        },
      ],
    },
    1,
  );

  // Verify
  expect(answer.outcome).toBe("not-reached");
});

it("a step without a caution where one was expected has the caution none", () => {
  // Exercise
  const answer = turnAnswer(
    {
      model: "gpt-6.2-sol",
      played: true,
      passed: false,
      turns: [
        {
          guidance: {
            kind: "click_step",
            instruction: "Clicca «Paga»",
            detail: null,
            target: { x: 12, y: 10, width: 40, height: 20 },
            caution_level: null,
          },
          failure: "caution none",
          offset_pixels: null,
          left_the_route: false,
        },
      ],
    },
    0,
  );

  // Verify
  expect(answer).toMatchObject({ outcome: "missed", caution: "none" });
});

it("a model that took another right route on an earlier screen is said to have left the route on a later one", () => {
  // Exercise
  const answer = turnAnswer(
    {
      model: "gpt-6.2-sol",
      played: true,
      passed: true,
      turns: [
        {
          guidance: {
            kind: "click_step",
            instruction: "Clicca «Esporta come PDF»",
            detail: null,
            target: { x: 300, y: 10, width: 40, height: 20 },
            caution_level: null,
          },
          failure: null,
          offset_pixels: null,
          left_the_route: true,
        },
      ],
    },
    1,
  );

  // Verify
  expect(answer).toMatchObject({ outcome: "not-reached", leftTheRoute: true });
});
