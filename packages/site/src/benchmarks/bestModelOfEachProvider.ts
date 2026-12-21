import type Benchmark from "./Benchmark.ts";
import rankedModels from "./rankedModels.ts";

/**
 * Each provider's best model: its first in the summary's order, so that it is
 * always the provider's first row there. Of two with the same overall score,
 * the one with the higher correctness is best, and of two with the same
 * correctness too, the one the run lists first. The models come in the
 * summary's order, so the provider of the best model comes first.
 */
export default function bestModelOfEachProvider(
  benchmark: Benchmark,
): Benchmark["models"] {
  return rankedModels(benchmark).filter(
    (model, index, models) =>
      models.findIndex(
        (otherModel) => otherModel.provider === model.provider,
      ) === index,
  );
}
