use serde::Deserialize;

use crate::provider_options::guidance_model::in_every_language::InEveryLanguage;

/// A model of the benchmark, as the guidance model's menu lists it.
#[derive(Debug, Deserialize)]
pub(crate) struct BenchmarkedModel {
    /// The ID that the configuration names it by.
    pub(crate) id: String,
    /// Its name, as the benchmarks page writes it.
    pub(crate) name: String,
    /// Which of its figures are the best of its provider's models.
    pub(crate) best: BestFigures,
    pub(crate) figures: InEveryLanguage<ModelFigures>,
}

/// Whether each figure of a model is the best of its provider's models.
#[derive(Debug, Deserialize)]
pub(crate) struct BestFigures {
    pub(crate) correctness: bool,
    pub(crate) time: bool,
    pub(crate) cost: bool,
}

/// A model's figures, as the benchmarks page writes them in one language.
#[derive(Debug, Deserialize)]
pub(crate) struct ModelFigures {
    /// Its share of cases right.
    pub(crate) correctness: String,
    /// Its response time, the 95th percentile.
    pub(crate) time: String,
    /// What 1,000 queries cost.
    pub(crate) cost: String,
}
