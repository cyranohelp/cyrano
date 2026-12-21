import { readFile } from "node:fs/promises";
import { expect, it } from "vitest";
import importedBenchmark from "./importedBenchmark.ts";
import modelMenuBenchmark from "./modelMenuBenchmark.ts";

it("keeps the settings window's model menu file as the imported benchmark makes it", async () => {
  // Setup SUT
  // None until a run is imported, while the settings window's crate always
  // embeds the model menu's file.
  if (!importedBenchmark) {
    throw new Error(
      "The desktop app's model menu needs an imported benchmark.",
    );
  }
  const committedText = await readFile(
    new URL(
      "../../../../crates/settings/src/provider_options/guidance_model/model_menu_benchmark.json",
      import.meta.url,
    ),
    "utf8",
  );

  // Exercise
  const derived = modelMenuBenchmark(importedBenchmark);

  // Verify
  const committed: unknown = JSON.parse(committedText);
  expect(committed).toEqual(derived);
});

it("lists each provider's models best overall score first", () => {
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
        model: "gemini-model",
        provider: "gemini" as const,
        passed_cases: 97,
        played_cases: 100,
        evals: [],
        p95_response_seconds: 5,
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
    ],
  };
  const menuBenchmark = modelMenuBenchmark(benchmark);

  // Verify
  expect(menuBenchmark.models.openai.map((model) => model.id)).toEqual([
    "fast-openai-model",
    "slow-openai-model",
  ]);
});

it("marks the lowest cost among one provider's models as the best", () => {
  // Exercise
  const benchmark = {
    run_seconds: 0,
    votes: 1,
    repetitions: 1,
    evals: [],
    cases: [],
    models: [
      {
        model: "dear-gemini-model",
        provider: "gemini" as const,
        passed_cases: 97,
        played_cases: 100,
        evals: [],
        p95_response_seconds: 5,
        median_offset_pixels: 1,
        cost_per_thousand_queries_dollars: 20,
      },
      {
        model: "cheap-gemini-model",
        provider: "gemini" as const,
        passed_cases: 97,
        played_cases: 100,
        evals: [],
        p95_response_seconds: 5,
        median_offset_pixels: 1,
        cost_per_thousand_queries_dollars: 10,
      },
      {
        model: "cheaper-openai-model",
        provider: "openai" as const,
        passed_cases: 97,
        played_cases: 100,
        evals: [],
        p95_response_seconds: 5,
        median_offset_pixels: 1,
        cost_per_thousand_queries_dollars: 2,
      },
    ],
  };
  const menuBenchmark = modelMenuBenchmark(benchmark);

  // Verify
  expect(
    menuBenchmark.models.gemini.map((model) => [model.id, model.best.cost]),
  ).toEqual([
    ["cheap-gemini-model", true],
    ["dear-gemini-model", false],
  ]);
});
