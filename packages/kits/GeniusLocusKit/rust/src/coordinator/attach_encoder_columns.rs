//! `EstateCoordinator::attach_encoder_columns`: Attach the encoder columns to the rows: the raw
//! span cosine and cross logit per slot (NaN where not scored), their orders over the buffer, and
//! the lexical rank from the plan-depth lexical read in place of the capped list position.

use super::*;

impl EstateCoordinator {
    /// Attach the encoder columns to the rows: the raw span cosine and cross
    /// logit per slot (NaN where not scored), their orders over the buffer,
    /// and the lexical rank from the plan-depth lexical read in place of the capped
    /// list position.
    pub(super) fn attach_encoder_columns(
        rows: &mut crate::recall_ranker::RecallRows,
        span_by_id: &HashMap<String, f32>,
        cross_by_id: &HashMap<String, f32>,
        lexical_rank_by_id: &HashMap<String, usize>,
    ) {
        rows.span = rows.ids.iter().map(|id| span_by_id.get(id).copied().unwrap_or(f32::NAN)).collect();
        rows.cross = rows.ids.iter().map(|id| cross_by_id.get(id).copied().unwrap_or(f32::NAN)).collect();
        let span = rows.span.clone();
        rows.record_lane_order("span", &span);
        let cross = rows.cross.clone();
        rows.record_lane_order("cross", &cross);
        rows.record_lane("bm25", lexical_rank_by_id, true);
    }
}
