import type Benchmark from "./Benchmark.ts";
import overallScore from "./overallScore.ts";
import passedShare from "./passedShare.ts";

/**
 * The benchmark's models, best overall score first, as every table lists them:
 * a model without one goes last, and equal ones go by their correctness.
 */
export default function rankedModels(
  benchmark: Benchmark,
): Benchmark["models"] {
  return [...benchmark.models].sort(
    (a, b) =>
      (overallScore(b) ?? -1) - (overallScore(a) ?? -1) ||
      passedShare(b) - passedShare(a),
  );
}
