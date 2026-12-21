import { expect, it } from "vitest";
import bestModelOfEachProvider from "./bestModelOfEachProvider.ts";

it("picks each provider's model with the best overall score", () => {
  // Exercise
  const benchmark = {
    run_seconds: 0,
    votes: 1,
    repetitions: 1,
    evals: [],
    cases: [],
    models: [
      {
        model: "slow-openai-model",
        provider: "openai" as const,
        passed_cases: 97,
        played_cases: 100,
        evals: [],
        p95_response_seconds: 14,
        median_offset_pixels: 1,
        cost_per_thousand_queries_dollars: 4,
      },
      {
        model: "fast-openai-model",
        provider: "openai" as const,
        passed_cases: 97,
        played_cases: 100,
        evals: [],
        p95_response_seconds: 5,
        median_offset_pixels: 1,
        cost_per_thousand_queries_dollars: 4,
      },
      {
        model: "dear-gemini-model",
        provider: "gemini" as const,
        passed_cases: 97,
        played_cases: 100,
        evals: [],
        p95_response_seconds: 5,
        median_offset_pixels: 1,
        cost_per_thousand_queries_dollars: 40,
      },
      {
        model: "cheap-gemini-model",
        provider: "gemini" as const,
        passed_cases: 97,
        played_cases: 100,
        evals: [],
        p95_response_seconds: 5,
        median_offset_pixels: 1,
        cost_per_thousand_queries_dollars: 8,
      },
    ],
  };
  const bestModels = bestModelOfEachProvider(benchmark);

  // Verify
  expect(bestModels.map((model) => model.model)).toEqual([
    "fast-openai-model",
    "cheap-gemini-model",
  ]);
});

it("puts first the provider whose best model has the best overall score", () => {
  // Exercise
  const benchmark = {
    run_seconds: 0,
    votes: 1,
    repetitions: 1,
    evals: [],
    cases: [],
    models: [
      {
        model: "openai-model",
        provider: "openai" as const,
        passed_cases: 97,
        played_cases: 100,
        evals: [],
        p95_response_seconds: 12,
        median_offset_pixels: 1,
        cost_per_thousand_queries_dollars: 4,
      },
      {
        model: "gemini-model",
        provider: "gemini" as const,
        passed_cases: 97,
        played_cases: 100,
        evals: [],
        p95_response_seconds: 5,
        median_offset_pixels: 1,
        cost_per_thousand_queries_dollars: 4,
      },
    ],
  };
  const bestModels = bestModelOfEachProvider(benchmark);

  // Verify
  expect(bestModels.map((model) => model.provider)).toEqual([
    "gemini",
    "openai",
  ]);
});

it("picks the more correct of two models without an overall score", () => {
  // Exercise
  const benchmark = {
    run_seconds: 0,
    votes: 1,
    repetitions: 1,
    evals: [],
    cases: [],
    models: [
      {
        model: "less-correct-model",
        provider: "openai" as const,
        passed_cases: 90,
        played_cases: 100,
        evals: [],
        p95_response_seconds: null,
        median_offset_pixels: 1,
        cost_per_thousand_queries_dollars: 4,
      },
      {
        model: "more-correct-model",
        provider: "openai" as const,
        passed_cases: 95,
        played_cases: 100,
        evals: [],
        p95_response_seconds: null,
        median_offset_pixels: 1,
        cost_per_thousand_queries_dollars: 4,
      },
    ],
  };
  const bestModels = bestModelOfEachProvider(benchmark);

  // Verify
  expect(bestModels.map((model) => model.model)).toEqual([
    "more-correct-model",
  ]);
});
