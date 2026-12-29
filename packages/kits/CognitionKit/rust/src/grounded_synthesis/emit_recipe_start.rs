use intellectus_lib::{report, StatSample};

use super::METRIC_RECIPE_RUN;

/// Emit a recipe-start metric. `ts` is caller-supplied epoch seconds (f64).
/// When monitoring is disabled, the report! macro argument is never evaluated:
/// off-path cost is a single atomic load + branch.
///
/// Emits cognitionkit.recipe.run with status "start".
#[inline(always)]
pub(crate) fn emit_recipe_start(recipe: &str, ts: f64) {
    // The report! macro short-circuits when Intellectus::is_enabled() is false.
    // The HashMap construction only occurs on the on-path.
    report!({
        let mut tags = std::collections::HashMap::new();
        tags.insert("recipe".to_string(), recipe.to_string());
        tags.insert("status".to_string(), "start".to_string());
        StatSample::metric(METRIC_RECIPE_RUN.to_string(), 1.0, tags, ts)
    });
}
