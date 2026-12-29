use super::DutyKind;
use crate::brain::span_encode_duty::SpanEncodeRan;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn commit_span_encode_duty(&mut self, handle: &EstateHandle, ran: Result<Option<SpanEncodeRan>, String>, now_millis: i64)
        -> Result<(usize, bool), GeniusLocusKitError> {
        let kind = DutyKind::SpanEncode;
        let (encoded, gave_way) = match ran.map_err(|e| Self::duty_failure(kind, e))? {
            Some(ran) => {
                let (encoded, gave_way) = self.commit_span_encode(handle, ran, now_millis).map_err(|e| Self::duty_failure(kind, e))?;
                (encoded.max(0) as usize, gave_way)
            }
            None => (0, false),
        };
        if gave_way || encoded >= self.provisioned_encoder_batch(handle) {
            return Ok((encoded, gave_way));
        }
        let remaining = self.estate_for(handle)?.count_span_index_debt()
            .map_err(|e| Self::duty_failure(kind, format!("span debt: {e}")))?;
        if remaining == 0 && self.settle_container_centroids(handle, now_millis)
            .map_err(|e| Self::duty_failure(kind, format!("centroid rebuild: {e}")))? {
            Ok((encoded + 1, false))
        } else {
            Ok((encoded, false))
        }
    }
}
