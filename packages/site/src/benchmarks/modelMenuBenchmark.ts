import type Language from "../languages/Language.ts";
import languages from "../languages/languages.ts";
import pagePath from "../languages/pagePath.ts";
import type Benchmark from "./Benchmark.ts";
import formattedFigures from "./formattedFigures.ts";
import modelName from "./modelName.ts";
import passedShare from "./passedShare.ts";
import rankedModels from "./rankedModels.ts";

type BenchmarkModel = Benchmark["models"][number];

/** A model as the desktop app's model menu lists it. */
interface ModelMenuModel {
  /** The ID that the configuration names it by. */
  id: string;
  name: string;
  /** Whether each figure is the best of its provider's models. */
  best: { correctness: boolean; time: boolean; cost: boolean };
  /** Its figures as the page writes them, in each language. */
  figures: Record<
    Language,
    { correctness: string; time: string; cost: string }
  >;
}

/**
 * What the desktop app's menu of guidance models shows of a benchmark, which
 * `importBenchmark.ts` writes into the settings window's crate beside the
 * benchmark, so that the desktop app needs neither Node nor the whole
 * benchmark.
 */
interface ModelMenuBenchmark {
  /** The benchmarks page's root-relative path, in each language. */
  benchmarks_page_paths: Record<Language, string>;
  /**
   * Each provider's models, best overall score first, as the summary lists
   * them.
   */
  models: Record<BenchmarkModel["provider"], ModelMenuModel[]>;
}

/** `value` of each of the site's languages. */
function inEveryLanguage<Value>(
  value: (language: Language) => Value,
): Record<Language, Value> {
  return Object.fromEntries(
    languages.map((language) => [language, value(language)]),
  ) as Record<Language, Value>;
}

/** The best value of a figure, where lower is better: none without values. */
function lowest(values: (number | null)[]): number | null {
  const present = values.filter((value) => value !== null);
  return present.length > 0 ? Math.min(...present) : null;
}

/** The models of one provider, best overall score first, with their figures. */
function menuModels(models: BenchmarkModel[]): ModelMenuModel[] {
  const best = {
    correctness: Math.max(...models.map((model) => passedShare(model))),
    time: lowest(models.map((model) => model.p95_response_seconds)),
    cost: lowest(
      models.map((model) => model.cost_per_thousand_queries_dollars),
    ),
  };
  return models.map((model) => ({
    id: model.model,
    name: modelName(model.model),
    best: {
      correctness: passedShare(model) === best.correctness,
      time: model.p95_response_seconds === best.time,
      cost: model.cost_per_thousand_queries_dollars === best.cost,
    },
    figures: inEveryLanguage((language) => {
      const figures = formattedFigures(model, language);
      return {
        correctness: figures.correctness,
        time: figures.time,
        cost: figures.cost,
      };
    }),
  }));
}

/**
 * What the desktop app's menu of guidance models shows of `benchmark`: each
 * provider's models, ranked, named and with their figures as the benchmarks
 * page ranks, names and writes them, the best figures among each provider's
 * models, and where the page is in each language.
 */
export default function modelMenuBenchmark(
  benchmark: Benchmark,
): ModelMenuBenchmark {
  const ranked = rankedModels(benchmark);
  const ofProvider = (provider: BenchmarkModel["provider"]) =>
    menuModels(ranked.filter((model) => model.provider === provider));
  return {
    benchmarks_page_paths: inEveryLanguage((language) =>
      pagePath(language, "benchmarks/"),
    ),
    models: { openai: ofProvider("openai"), gemini: ofProvider("gemini") },
  };
}
