import type Language from "../languages/Language.ts";
import type Benchmark from "./Benchmark.ts";
import overallScore from "./overallScore.ts";
import passedShare from "./passedShare.ts";

/** A model's figures as the page writes them: a dash for one it lacks. */
interface FormattedFigures {
  /** Its overall score, whole. */
  overall: string;
  /** Its share of cases right, as a whole percentage. */
  correctness: string;
  /** Its distance from the target's centre, in pixels to a tenth. */
  precision: string;
  /** Its response time, in seconds to a tenth. */
  time: string;
  /** What 1,000 queries cost, in dollars to the cent. */
  cost: string;
}

/**
 * The figures of `model`, in `language`, as both the summary and the best
 * model's card write them, so that the two always agree.
 */
export default function formattedFigures(
  model: Benchmark["models"][number],
  language: Language,
): FormattedFigures {
  const percent = new Intl.NumberFormat(language, { style: "percent" });
  const decimal = new Intl.NumberFormat(language, {
    maximumFractionDigits: 1,
  });
  const wholeNumber = new Intl.NumberFormat(language, {
    maximumFractionDigits: 0,
  });
  const cents = new Intl.NumberFormat(language, {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  });
  const withUnit = (
    value: number | null,
    format: Intl.NumberFormat,
    unit: string,
  ) => (value === null ? "–" : `${format.format(value)} ${unit}`);
  const overall = overallScore(model);
  return {
    overall: overall === null ? "–" : wholeNumber.format(overall),
    correctness: percent.format(passedShare(model)),
    precision: withUnit(model.median_offset_pixels, decimal, "px"),
    time: withUnit(model.p95_response_seconds, decimal, "s"),
    cost: withUnit(model.cost_per_thousand_queries_dollars, cents, "$"),
  };
}
