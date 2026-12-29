use std::sync::Arc;

use corpus_kit::encoder::SpanEncoder;

use super::SpanEncodeWork;
use crate::coordinator::EstateCoordinator;
use crate::encoder_compute_units::EncoderLane;
use crate::fact_vectors::FactVectorBatchPrep;
use crate::span_encoder_lane_watch::SpanEncoderLaneWatch;
use crate::EstateHandle;

impl EstateCoordinator {
    pub(crate) fn prepare_span_encode_work(&self, handle: &EstateHandle, now_millis: i64) -> Result<Option<SpanEncodeWork>, String> {
        let Some(store) = self.vector_stores.get(handle).cloned() else {
            return Ok(None);
        };
        if self.span_encode_lane_off_reason(handle).is_some() {
            return Ok(None);
        }
        let limit = self.provisioned_encoder_batch(handle);
        let encoder = self.span_encoder_for_lane(handle, EncoderLane::Bulk, now_millis)
            .filter(|_| self.span_encoder_lane_dead_cause(handle).is_none())
            .zip(self.span_encoder_lane(handle))
            .map(|(base, lane)| if lane.is_watch(base.as_ref()) { base } else {
                Arc::new(SpanEncoderLaneWatch { base, lane }) as Arc<dyn SpanEncoder>
            });
        let estate = self.estate_for(handle).map_err(|e| e.to_string())?.clone();
        let facts = match encoder {
            Some(_) => self.prepare_fact_vector_batch(handle, &store, limit).map_err(|e| e.to_string())?,
            None => FactVectorBatchPrep::default(),
        };
        Ok(Some(SpanEncodeWork { estate, store, encoder, limit, facts, now_millis }))
    }
}
