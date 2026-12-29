use intellectus_lib::{report, StatSample};

use super::METRIC_RECIPE_RUN;

/// Emit a recipe-complete metric. `step_count` is the number of discrete
/// items processed (recalled drawers or benchmarked plans). When monitoring
/// is disabled, zero cost.
///
/// Emits cognitionkit.recipe.run with status "complete" and step_count tag.
#[inline(always)]
pub(crate) fn emit_recipe_complete(recipe: &str, step_count: usize, ts: f64) {
    report!({
        let mut tags = std::collections::HashMap::new();
        tags.insert("recipe".to_string(), recipe.to_string());
        tags.insert("status".to_string(), "complete".to_string());
        tags.insert("step_count".to_string(), step_count.to_string());
        StatSample::metric(METRIC_RECIPE_RUN.to_string(), step_count as f64, tags, ts)
    });
}
