//! `EstateCoordinator::span_encoder_for_lane`: The span encoder `lane` uses for `handle` at
//! `now_millis`: the registered (recall) encoder, which the bulk lanes share while
//! `encoder.bulk_compute_unit` equals `encoder.compute_unit`, or else the bulk lanes' own encoder,
//! held until close, with a failed load retried on the cross encoder's back-off.

use super::*;
use crate::encoder_compute_units::EncoderLane;

enum BulkLoadFailure {
    LaneTurnedOff,
    NoModelDirectory,
    Unavailable(String),
}

impl EstateCoordinator {
    /// The span encoder `lane` uses for `handle` at `now_millis`, or `None`
    /// while the span-encoder lane is dead or no recall encoder is registered.
    /// The recall lane, and the bulk lanes while the two compute units match,
    /// get the registered encoder. When they differ, the bulk lanes get their
    /// own encoder on `encoder.bulk_compute_unit`, built on the first bulk
    /// request and held until close: no idle point releases it. A failed bulk
    /// load prints one line and records a retry time: a bulk request before it
    /// gets `None` without a load attempt, the first at or after it loads
    /// again. The wait is `CrossEncoderTimings::retry_wait_millis` of the
    /// consecutive failures (30 s doubling to a 30 min cap by default). A
    /// successful load or a close clears the failure. A lane-fatal load error
    /// turns the lane off instead, and a missing model directory is logged
    /// once; neither records a retry time.
    pub fn span_encoder_for_lane(
        &self,
        handle: &EstateHandle,
        lane: EncoderLane,
        now_millis: i64,
    ) -> Option<Arc<dyn SpanEncoder>> {
        if self.span_encoder_lane_dead_cause(handle).is_some() {
            return None;
        }
        let recall = self.span_encoders.get(handle)?;
        if lane == EncoderLane::Recall || self.encoder_compute_units.shares_one_encoder() {
            return Some(Arc::clone(recall));
        }
        let failures = match self.bulk_span_encoders.borrow().get(handle) {
            Some(BulkSpanEncoderSlot::Loaded(bulk)) => return Some(Arc::clone(bulk)),
            Some(BulkSpanEncoderSlot::Failed { retry_at_millis, .. }) if now_millis < *retry_at_millis => return None,
            Some(BulkSpanEncoderSlot::Failed { failures, .. }) => *failures,
            None => 0,
        };
        self.load_bulk_span_encoder(handle, recall.spec().clone(), failures, now_millis)
    }

    fn load_bulk_span_encoder(
        &self,
        handle: &EstateHandle,
        spec: corpus_kit::encoder::EncoderModelSpec,
        failures: u32,
        now_millis: i64,
    ) -> Option<Arc<dyn SpanEncoder>> {
        let unit = self.encoder_compute_units.bulk;
        let failure = |e: corpus_kit::encoder::EncoderError| {
            if !crate::span_encoder_lane_fault::is_lane_fatal(&e) {
                return BulkLoadFailure::Unavailable(format!("{e}"));
            }
            let cause = crate::span_encoder_lane_cause::span_encoder_lane_cause("bulk lane load", &e);
            self.turn_span_encoder_lane_off(handle, &spec, cause);
            BulkLoadFailure::LaneTurnedOff
        };
        let built: Result<Arc<dyn SpanEncoder>, BulkLoadFailure> = self
            .model_directory_resolver
            .model_dir_for(&spec.model_id)
            .ok_or(BulkLoadFailure::NoModelDirectory)
            .and_then(|dir| {
                let batch = self.provisioned_encoder_batch(handle);
                let threads = corpus_kit::encoder::configured_encode_threads();
                self.make_span_encoder(&spec, unit, &dir, batch, threads).map_err(failure)
            });
        match built {
            Ok(encoder) => {
                let encoder = self.watched_span_encoder(handle, encoder);
                let placement = crate::encoder_placement::EncoderPlacementReport::from_placement(
                    crate::encoder_placement::EncoderPlacementKind::Span,
                    EncoderLane::Bulk,
                    spec.model_id.clone(),
                    unit,
                    encoder.compute_placement(),
                );
                eprintln!("{}", placement.serve_line(&handle.estate_uuid));
                self.bulk_span_encoders.borrow_mut().insert(*handle, BulkSpanEncoderSlot::Loaded(Arc::clone(&encoder)));
                Some(encoder)
            }
            Err(BulkLoadFailure::LaneTurnedOff) => None,
            Err(BulkLoadFailure::NoModelDirectory) => {
                self.log_encoder_lane_off(
                    handle,
                    &format!("no model directory for {}; the bulk lane on {} has no encoder", spec.model_id, unit.as_str()),
                );
                None
            }
            Err(BulkLoadFailure::Unavailable(reason)) => {
                let failures = failures + 1;
                let wait = self.cross_encoder_timings.get().retry_wait_millis(failures);
                eprintln!(
                    "mootx01 encoder: estate {} {} bulk lane on {} unavailable ({reason}); retry in {} s (attempt {failures})",
                    uuid_to_str(&handle.estate_uuid),
                    spec.model_id,
                    unit.as_str(),
                    wait / 1000
                );
                self.bulk_span_encoders
                    .borrow_mut()
                    .insert(*handle, BulkSpanEncoderSlot::Failed { failures, retry_at_millis: now_millis.saturating_add(wait) });
                None
            }
        }
    }
}
