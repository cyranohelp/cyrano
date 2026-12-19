import { expect, it } from "vitest";
import overallScore from "./overallScore.ts";

it("ranks a nearly perfect, fast and cheap model above a perfect one that is slow and dear", () => {
  // Exercise
  const fastAndCheap = overallScore({
    model: "a-model",
    provider: "openai",
    passed_cases: 97,
    played_cases: 100,
    evals: [],
    p95_response_seconds: 5,
    median_offset_pixels: 1,
    cost_per_thousand_queries_dollars: 4,
  });
  const slowAndDear = overallScore({
    model: "a-model",
    provider: "openai",
    passed_cases: 99,
    played_cases: 100,
    evals: [],
    p95_response_seconds: 13,
    median_offset_pixels: 1,
    cost_per_thousand_queries_dollars: 34,
  });

  // Verify
  expect(fastAndCheap).toBeGreaterThan(3 * (slowAndDear ?? 0));
});

it("keeps some value for a model as slow as 15 seconds", () => {
  // Exercise
  const score = overallScore({
    model: "a-model",
    provider: "openai",
    passed_cases: 97,
    played_cases: 100,
    evals: [],
    p95_response_seconds: 15,
    median_offset_pixels: 1,
    cost_per_thousand_queries_dollars: 4,
  });

  // Verify
  expect(score).toBeGreaterThan(5);
});

it("gives no score to a model without a cost", () => {
  // Exercise
  const score = overallScore({
    model: "a-model",
    provider: "openai",
    passed_cases: 97,
    played_cases: 100,
    evals: [],
    p95_response_seconds: 5,
    median_offset_pixels: 1,
    cost_per_thousand_queries_dollars: null,
  });

  // Verify
  expect(score).toBeNull();
});
