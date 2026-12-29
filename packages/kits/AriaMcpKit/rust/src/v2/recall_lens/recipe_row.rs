//! One recipe match projected as a structured v2 recall row.
use serde_json::Value;

use super::{v2_candidate_from_drawer, v2_row_span_text};

pub(super) fn recipe_row(
    drawer: &locus_kit::drawer::Drawer,
    room: Option<String>,
    score: Option<f64>,
    retrieval_source: Option<String>,
    span_hit: Option<&genius_locus_kit::span_rerank::SpanRerankHit>,
) -> Value {
    let mut row = v2_candidate_from_drawer(drawer);
    row.span_text = v2_row_span_text(drawer, span_hit);
    row.room = room;
    row.score = score;
    row.retrieval_source = retrieval_source;
    crate::result_composer::structured_row_object(&row)
}
