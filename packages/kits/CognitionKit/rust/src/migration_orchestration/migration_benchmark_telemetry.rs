use intellectus_lib::{report, StatSample};


// MARK: - Telemetry helpers

/// Emit a recipe-start metric for migration_benchmark. `ts` is caller-captured
/// epoch seconds. The report! macro short-circuits when monitoring is disabled:
/// off-path cost is a single atomic load + branch, zero allocation.
#[inline(always)]
pub(super) fn emit_recipe_start_mb(ts: f64) {
    report!({
        let mut tags = std::collections::HashMap::new();
        tags.insert("recipe".to_string(), "migration_benchmark".to_string());
        tags.insert("status".to_string(), "start".to_string());
        StatSample::metric(
            crate::grounded_synthesis::METRIC_RECIPE_RUN.to_string(),
            1.0,
            tags,
            ts,
        )
    });
}

/// Emit a recipe-complete metric for migration_benchmark. `step_count` is the
/// number of plans benchmarked. Byte-identical output regardless of monitoring
/// state (C-Det: return value is assembled before this call).
#[inline(always)]
pub(super) fn emit_recipe_complete_mb(step_count: usize, ts: f64) {
    report!({
        let mut tags = std::collections::HashMap::new();
        tags.insert("recipe".to_string(), "migration_benchmark".to_string());
        tags.insert("status".to_string(), "complete".to_string());
        tags.insert("step_count".to_string(), step_count.to_string());
        StatSample::metric(
            crate::grounded_synthesis::METRIC_RECIPE_RUN.to_string(),
            step_count as f64,
            tags,
            ts,
        )
    });
}
