use cyrano_ai_support_session::QueryTokens;

/// A model's list price on its AI provider's standard tier, in US dollars per
/// million tokens, for prompts shorter than any long-context price begins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ModelPrice {
    pub(crate) input: f64,
    pub(crate) cached_input: f64,
    pub(crate) output: f64,
}

impl ModelPrice {
    /// The price of the benchmarked `model`, if the table has it, as its
    /// provider's price page showed it on 2026-12-19.
    pub(crate) fn of_model(model: &str) -> Option<ModelPrice> {
        let (input, cached_input, output) = match model {
            "gpt-6.1-terra" => (1.00, 0.05, 5.00),
            "gpt-6.2-sol" => (2.00, 0.10, 10.00),
            "gpt-6.3-astra" => (8.00, 0.40, 40.00),
            "gemini-4-neon" => (3.00, 0.15, 15.00),
            // The page names it Gemini Helium, `gemini-helium`, which the API
            // also serves as `gemini-4-helium`, the ID of an earlier run.
            "gemini-helium" | "gemini-4-helium" => (1.50, 0.075, 7.50),
            // The standard price from 2027-01-01, not the introductory half
            // price that ends on 2026-12-31.
            "gemini-3.8-flash" => (1.50, 0.15, 7.50),
            _unpriced_model => return None,
        };
        Some(ModelPrice { input, cached_input, output })
    }

    /// What `query_tokens` costs, in US dollars.
    pub(crate) fn cost(&self, query_tokens: QueryTokens) -> f64 {
        let uncached_input_tokens = query_tokens.input_tokens.saturating_sub(query_tokens.cached_input_tokens);
        (uncached_input_tokens as f64 * self.input
            + query_tokens.cached_input_tokens as f64 * self.cached_input
            + query_tokens.output_tokens as f64 * self.output)
            / 1_000_000.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_input_tokens_cost_the_cached_price_and_the_rest_of_the_input_the_full_one() {
        // Setup SUT
        let model_price = ModelPrice { input: 2.0, cached_input: 0.1, output: 10.0 };

        // Exercise
        let cost =
            model_price.cost(QueryTokens { input_tokens: 3_000_000, cached_input_tokens: 1_000_000, output_tokens: 0 });

        // Verify
        assert!((cost - 4.1).abs() < 1e-9);
    }

    #[test]
    fn output_tokens_cost_the_output_price() {
        // Setup SUT
        let model_price = ModelPrice { input: 2.0, cached_input: 0.1, output: 10.0 };

        // Exercise
        let cost = model_price.cost(QueryTokens { input_tokens: 0, cached_input_tokens: 0, output_tokens: 500_000 });

        // Verify
        assert!((cost - 5.0).abs() < 1e-9);
    }

    #[test]
    fn a_model_missing_from_the_table_has_no_price() {
        // Exercise and verify
        assert_eq!(ModelPrice::of_model("gpt-unknown"), None);
    }
}
