use super::{SpanEncodeFailing, SpanEncodeRan};
use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

impl EstateCoordinator {
    pub(crate) fn commit_span_encode(&self, handle: &EstateHandle, ran: SpanEncodeRan, now_millis: i64)
        -> Result<(i64, bool), String> {
        let lane = self.span_encoder_lanes.borrow().get(handle).cloned();
        if let Some(lane) = lane {
            lane.record_failing(SpanEncodeFailing::from_batch(&ran.drawers));
        }
        if !ran.drawers.encoded_source_ids.is_empty() {
            self.fold_freshly_encoded_container_centroid_sources(handle, &ran.drawers.encoded_source_ids, now_millis)
                .map_err(|e| format!("centroid fold: {e}"))?;
        }
        let facts = self
            .write_fact_vector_batch(handle, ran.facts, ran.fact_halves, &ran.store, now_millis)
            .map_err(|e| e.to_string())?;
        Ok(((ran.drawers.encoded + facts.encoded + facts.reclaimed) as i64, ran.drawers.gave_way || facts.gave_way))
    }
}
