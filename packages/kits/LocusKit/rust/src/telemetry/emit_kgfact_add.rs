use intellectus_lib::{StatSample, report};
use uuid::Uuid;

/// Emit a KGFact-add metric at the `add_kg_fact` operation boundary.
///
/// Called after the insert completes inside `DrawerStoreCore::add_kg_fact`.
/// `now_secs` is the fact's own `filed_at` converted from epoch milliseconds.
///
/// Emits one metric:
/// - `locuskit.kgfact.add_count`: 1.0 per successful insertion.
///
/// Tags: `estate`. Tracks knowledge-graph growth rate per estate.
#[inline(always)]
pub(crate) fn emit_kgfact_add(now_secs: f64, estate: &Uuid) {
    let estate_tag = estate.to_string();
    report!({
        let mut tags = std::collections::HashMap::new();
        tags.insert("estate".to_string(), estate_tag.clone());
        StatSample::metric(
            "locuskit.kgfact.add_count".to_string(),
            1.0,
            tags,
            now_secs,
        )
    });
}
