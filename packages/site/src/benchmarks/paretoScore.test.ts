import { expect, it } from "vitest";
import type Benchmark from "./Benchmark.ts";
import paretoScore from "./paretoScore.ts";

/** A model of 100 cases, with its passed cases, time and cost. */
function model(
  passedCases: number,
  seconds: number | null,
  dollars: number | null,
): Benchmark["models"][number] {
  return {
    model: "a-model",
    provider: "openai",
    passed_cases: passedCases,
    played_cases: 100,
    evals: [],
    p95_response_seconds: seconds,
    median_offset_pixels: 1,
    cost_per_thousand_queries_dollars: dollars,
  };
}

it("ranks a nearly perfect, fast and cheap model above a perfect one that is slow and dear", () => {
  // Exercise
  const fastAndCheap = paretoScore(model(97, 5, 4));
  const slowAndDear = paretoScore(model(99, 13, 34));

  // Verify
  expect(fastAndCheap).toBeGreaterThan(3 * (slowAndDear ?? 0));
});

it("keeps some value for a model as slow as 15 seconds", () => {
  // Exercise
  const score = paretoScore(model(97, 15, 4));

  // Verify
  expect(score).toBeGreaterThan(5);
});

it("gives no score to a model without a cost", () => {
  // Exercise and verify
  expect(paretoScore(model(97, 5, null))).toBeNull();
});
