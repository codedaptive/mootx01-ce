//! `EstateCoordinator::watched_span_encoder`: a span encoder bound to its
//! estate's lane.

use std::sync::Arc;

use corpus_kit::encoder::SpanEncoder;

use super::{EstateCoordinator, EstateHandle};
use crate::span_encoder_lane_watch::SpanEncoderLaneWatch;

impl EstateCoordinator {
    /// `encoder` watched for the lane of `handle` in this open
    /// (`SpanEncoderLaneWatch`): an encoding begun while the lane is dead
    /// fails with `EncoderError::ModelDead` and the lane's cause, and a
    /// lane-fatal error from its encodings turns this open's lane off.
    /// `encoder` unchanged when the estate's storage is not retained (no lane
    /// can be made for it). An encoder this open's lane already watches (a watch
    /// this function made for this open) is returned unchanged, so a call site
    /// may watch an encoder whatever its source; a watch made for an earlier
    /// open or another estate is watched again for this one, since the dead
    /// lane is a state of one open (`GENIUSLOCUSKIT_SPEC`, the dead lane).
    pub(crate) fn watched_span_encoder(&self, handle: &EstateHandle, encoder: Arc<dyn SpanEncoder>) -> Arc<dyn SpanEncoder> {
        let Some(lane) = self.span_encoder_lane(handle) else {
            return encoder;
        };
        if lane.is_watch(&*encoder) {
            return encoder;
        }
        let watch: Arc<dyn SpanEncoder> = Arc::new(SpanEncoderLaneWatch { base: encoder, lane: Arc::clone(&lane) });
        lane.record_watch(&watch);
        watch
    }
}
