import type Benchmark from "./Benchmark.ts";
import passedShare from "./passedShare.ts";

/**
 * How much of its value a measure keeps, from 1 to near 0: half at `half`, and
 * falling the faster the higher `steepness`. It never reaches 0, so that a
 * model barely usable on one measure still ranks among the others by the rest.
 */
function kept(measure: number, half: number, steepness: number): number {
  return 1 / (1 + (measure / half) ** steepness);
}

/**
 * A model's overall score: how much sense it makes for Cyrano, from 0 to 100,
 * the product of what its errors, its response time and its cost leave of its
 * value, so that one poor measure sinks the others. Half the value goes at 7%
 * of cases wrong, at 8 seconds and at $25 for 1,000 queries; under 90% right,
 * past 15 seconds or past $50, a model keeps little. None without a time or a
 * cost.
 */
export default function overallScore(
  model: Benchmark["models"][number],
): number | null {
  const seconds = model.p95_response_seconds;
  const dollars = model.cost_per_thousand_queries_dollars;
  if (seconds === null || dollars === null) {
    return null;
  }
  const errorShare = 1 - passedShare(model);
  return (
    100 * kept(errorShare, 0.07, 3) * kept(seconds, 8, 3) * kept(dollars, 25, 2)
  );
}
