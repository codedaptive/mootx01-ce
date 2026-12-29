use intellectus_lib::{StatSample, report};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use uuid::Uuid;

/// Emit drawer-query (read) metrics at the query operation boundary.
///
/// Called by `DrawerStoreCore::drawers_in_wing` (including its empty-wing
/// return), `all_drawers`, and the four bounded full/projected ASC/DESC scans.
/// Each sample's timestamp is wall-clock epoch seconds read behind `report!`.
///
/// Emits two metrics:
/// - `locuskit.drawer.query_latency_ms`: wall time for the query.
/// - `locuskit.drawer.query_result_count`: number of drawers returned.
///
/// Tags: `estate`, `query` — "wing", "all", "all_bounded",
/// "all_bounded_structured", "all_bounded_desc", or "all_bounded_structured_desc".
#[inline(always)]
pub(crate) fn emit_drawer_query(
    start: &Instant,
    result_count: usize,
    estate: &Uuid,
    query_label: &str,
) {
    let estate_tag = estate.to_string();
    let query_tag = query_label.to_string();
    // Latency metric: full query cost including storage scan.
    report!({
        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
        let mut tags = std::collections::HashMap::new();
        tags.insert("estate".to_string(), estate_tag.clone());
        tags.insert("query".to_string(), query_tag.clone());
        // Preserve signed epoch seconds even if the system clock is pre-epoch;
        // a telemetry timestamp must not panic or change the query's result.
        let now_secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or_else(
            |error| -error.duration().as_secs_f64(),
            |duration| duration.as_secs_f64(),
        );
        StatSample::metric(
            "locuskit.drawer.query_latency_ms".to_string(),
            elapsed_ms,
            tags,
            now_secs,
        )
    });
    // Result count metric: how many drawers were returned.
    // Useful for detecting empty-wing and large-corpus conditions.
    report!({
        let mut tags = std::collections::HashMap::new();
        tags.insert("estate".to_string(), estate_tag.clone());
        tags.insert("query".to_string(), query_tag.clone());
        let now_secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or_else(
            |error| -error.duration().as_secs_f64(),
            |duration| duration.as_secs_f64(),
        );
        StatSample::metric(
            "locuskit.drawer.query_result_count".to_string(),
            result_count as f64,
            tags,
            now_secs,
        )
    });
}
