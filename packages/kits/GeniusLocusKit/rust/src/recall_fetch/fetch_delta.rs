// recall_fetch/fetch_delta.rs — fetches the per-call cells a record lacks.

use std::sync::Arc;

use locus_kit::estate::Estate;

use crate::recall::GLKRecallRequest;
use crate::recall_plan::{RecallNeeds, RecallSignal};
use crate::span_rerank::SpanRerankSource;
use super::{fetch_span_rows, RecallFetched};
/// Fetch the per-call cells a record lacks: the span
/// rows of every pool row, the ratings, the chest-diversity preference. A
/// cached record extends to a later call whose technique reads them.
pub fn fetch_delta(
    needs: &RecallNeeds,
    request: &GLKRecallRequest,
    estate: &Estate,
    span_source: Option<&Arc<SpanRerankSource>>,
    preferences: Option<&crate::estate_preference_table::EstatePreferenceTable>,
    f: &mut RecallFetched,
) -> Result<(), crate::coordinator::VerbDispatchError> {
    if needs.fill.contains(&RecallSignal::Span) {
        let ids = f.sorted_ids.clone();
        fetch_span_rows(&ids, request, span_source, f);
    }
    if needs.fill.contains(&RecallSignal::Ratings) && !f.ratings_fetched {
        let id_refs: Vec<&str> = f.sorted_ids.iter().map(String::as_str).collect();
        let rows = estate.recall_ratings(&id_refs)
            .map_err(|e| crate::coordinator::remap("recall", "", e))?;
        f.reads.rating_reads += 1;
        f.ratings_fetched = true;
        for r in rows { f.rating_by_id.insert(r.drawer_id, r.rating as f32); }
    }
    if request.chest_diversity.is_none() && !f.preference_fetched {
        f.chest_diversity_preference = preferences
            .and_then(|table| table.setting(crate::estate_preference::EstatePreferenceKey::ChestRecallDiversity.as_str()).ok().flatten());
        f.reads.preference_reads += 1;
        f.preference_fetched = true;
    }
    f.needs = f.needs.union(needs);
    Ok(())
}
