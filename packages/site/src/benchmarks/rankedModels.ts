import type Benchmark from "./Benchmark.ts";
import paretoScore from "./paretoScore.ts";
import passedShare from "./passedShare.ts";

/**
 * The benchmark's models, best Pareto score first, as every table lists them: a
 * model without one goes last, and equal ones go by their score.
 */
export default function rankedModels(
  benchmark: Benchmark,
): Benchmark["models"] {
  return [...benchmark.models].sort(
    (a, b) =>
      (paretoScore(b) ?? -1) - (paretoScore(a) ?? -1) ||
      passedShare(b) - passedShare(a),
  );
}
