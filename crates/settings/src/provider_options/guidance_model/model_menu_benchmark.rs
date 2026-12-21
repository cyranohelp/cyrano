use std::sync::LazyLock;

use cyrano_configuration::{KeyedAiProvider, Language};
use serde::Deserialize;

use crate::provider_options::guidance_model::benchmarked_model::BenchmarkedModel;
use crate::provider_options::guidance_model::in_every_language::InEveryLanguage;

/// The site, before the benchmarks page's path.
const SITE_URL: &str = "https://cyrano.help";

/// What the guidance model's menu shows of the benchmark that the site
/// shows: each provider's models, best overall score first, with their names
/// and figures, and where the benchmarks page is in each language. The
/// site's import writes `model_menu_benchmark.json` from the benchmark with
/// the site's own code, which ranks, names and formats the models, so that
/// none of it is defined here a second time, and a new run changes the menu
/// without a change of code; a test of the site fails while the file and the
/// benchmark disagree.
#[derive(Debug, Deserialize)]
pub(crate) struct ModelMenuBenchmark {
    benchmarks_page_paths: InEveryLanguage<String>,
    models: ProviderModels,
}

/// The benchmarked models of each AI provider reached with a provider key.
#[derive(Debug, Deserialize)]
struct ProviderModels {
    openai: Vec<BenchmarkedModel>,
    gemini: Vec<BenchmarkedModel>,
}

/// The file is the build's own, not a boundary: it is parsed as it is, and a
/// test parses it.
static EMBEDDED_MODEL_MENU_BENCHMARK: LazyLock<ModelMenuBenchmark> = LazyLock::new(|| {
    serde_json::from_str(include_str!("model_menu_benchmark.json"))
        .expect("the site's import writes the model menu's benchmark in its format")
});

impl ModelMenuBenchmark {
    /// The benchmark that the desktop app was built with.
    pub(crate) fn embedded() -> &'static ModelMenuBenchmark {
        &EMBEDDED_MODEL_MENU_BENCHMARK
    }

    /// The benchmarked models of `keyed_ai_provider`, best overall score
    /// first.
    pub(crate) fn models(&self, keyed_ai_provider: KeyedAiProvider) -> &[BenchmarkedModel] {
        match keyed_ai_provider {
            KeyedAiProvider::OpenAi => &self.models.openai,
            KeyedAiProvider::Gemini => &self.models.gemini,
        }
    }

    /// The benchmarks page in `language`.
    pub(crate) fn benchmarks_page_url(&self, language: Language) -> String {
        format!("{SITE_URL}{}", self.benchmarks_page_paths.of(language))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_benchmark_lists_models_of_both_ai_providers() {
        // Exercise
        let model_menu_benchmark = ModelMenuBenchmark::embedded();

        // Verify
        assert!(!model_menu_benchmark.models(KeyedAiProvider::OpenAi).is_empty());
        assert!(!model_menu_benchmark.models(KeyedAiProvider::Gemini).is_empty());
    }

    #[test]
    fn the_benchmarks_page_in_italian_is_under_the_sites_italian_path() {
        // Exercise
        let benchmarks_page_url = ModelMenuBenchmark::embedded().benchmarks_page_url(Language::Italian);

        // Verify
        assert_eq!(benchmarks_page_url, "https://cyrano.help/it/benchmarks/");
    }
}
