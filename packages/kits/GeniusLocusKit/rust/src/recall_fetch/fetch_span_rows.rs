// recall_fetch/fetch_span_rows.rs — reads the span query vector and the span rows not yet held.

use std::sync::Arc;

use crate::recall::{GLKRecallRequest, RecallShape};
use crate::span_rerank::SpanRerankSource;
use super::RecallFetched;
/// Read the span encoder's query vector (once per record) and the span rows of
/// `ids` not yet held, in one read. Runs while an encoder is registered, the
/// query has text and `signal:encoder` is not 0. A failure marks the record;
/// the compute stage records `spanRerank` and leaves the column unscored.
pub fn fetch_span_rows(
    ids: &[String],
    request: &GLKRecallRequest,
    span_source: Option<&Arc<SpanRerankSource>>,
    f: &mut RecallFetched,
) {
    let query = request.query_text.as_deref().unwrap_or("");
    let Some(source) = span_source else { return };
    if ids.is_empty() || query.is_empty() || f.span_failure.is_some()
        || RecallShape::weight_or_default(&request.recall_shape, RecallShape::SIGNAL_ENCODER) == 0.0
    {
        return;
    }
    if f.span_query_vector.is_none() {
        f.reads.span_query_encodes += 1;
        match source.encoder.encode_query(query) {
            Ok(v) => f.span_query_vector = Some(v),
            Err(e) => { f.span_failure = Some(e.to_string()); f.transient_failure = true; return; }
        }
    }
    let missing: Vec<String> = ids.iter().filter(|id| !f.span_rows_by_id.contains_key(*id)).cloned().collect();
    if missing.is_empty() || f.span_query_vector.as_ref().map_or(true, |v| v.is_empty()) { return; }
    f.reads.span_row_reads += 1;
    match source.store.span_vectors(&missing, source.encoder.model_id()) {
        Ok(mut rows) => {
            for id in missing { let r = rows.remove(&id).unwrap_or_default(); f.span_rows_by_id.insert(id, r); }
        }
        Err(e) => { f.span_failure = Some(e.to_string()); f.transient_failure = true; }
    }
}
