import { expect, it } from "vitest";
import formattedFigures from "./formattedFigures.ts";

it("writes a model's cost in dollars to the cent, in the page's language", () => {
  // Exercise
  const figures = formattedFigures(
    {
      model: "a-model",
      provider: "openai",
      passed_cases: 97,
      played_cases: 100,
      evals: [],
      p95_response_seconds: 5,
      median_offset_pixels: 1,
      cost_per_thousand_queries_dollars: 3.5957,
    },
    "it",
  );

  // Verify
  expect(figures.cost).toBe("3,60 $");
});

it("writes a dash for the response time of a model without one", () => {
  // Exercise
  const figures = formattedFigures(
    {
      model: "a-model",
      provider: "openai",
      passed_cases: 97,
      played_cases: 100,
      evals: [],
      p95_response_seconds: null,
      median_offset_pixels: 1,
      cost_per_thousand_queries_dollars: 4,
    },
    "en",
  );

  // Verify
  expect(figures.time).toBe("–");
});
