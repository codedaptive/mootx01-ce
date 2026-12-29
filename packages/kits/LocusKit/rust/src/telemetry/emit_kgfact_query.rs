use intellectus_lib::{StatSample, report};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

/// Emit a KGFact-query metric at the query operation boundary.
///
/// Called after the result `Vec<KGFact>` is assembled inside
/// `DrawerStoreCore::kg_facts_for_drawer`, `all_kg_facts`, and
/// `all_kg_facts_including_retired`. The timestamp is wall-clock epoch seconds
/// sampled inside `report!`, so disabled monitoring skips the timestamp clock.
///
/// Emits one metric:
/// - `locuskit.kgfact.query_result_count`: number of facts returned.
///
/// Tags: `estate`, `query` — "drawer" for the per-drawer path, "all" for
/// the estate-wide path, "timeline" for all history, including retired facts.
#[inline(always)]
pub(crate) fn emit_kgfact_query(
    result_count: usize,
    estate: &Uuid,
    query_label: &str,
) {
    let estate_tag = estate.to_string();
    let query_tag = query_label.to_string();
    report!({
        let mut tags = std::collections::HashMap::new();
        tags.insert("estate".to_string(), estate_tag.clone());
        tags.insert("query".to_string(), query_tag.clone());
        let now_secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or_else(
            |error| -error.duration().as_secs_f64(),
            |duration| duration.as_secs_f64(),
        );
        StatSample::metric(
            "locuskit.kgfact.query_result_count".to_string(),
            result_count as f64,
            tags,
            now_secs,
        )
    });
}
