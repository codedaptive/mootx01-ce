use super::*;

impl EstateCoordinator {
    /// One `spanEncode` cycle with the encoder and store supplied: the fact
    /// batch's retired-fact sweep and read of up to `limit` owed facts
    /// (`prepare_fact_vector_batch`), the drawer batch, then the owed facts'
    /// two vectors encoded and written. Called by the handle-only cycle
    /// `run_span_encode_batch`.
    ///
    /// `encoder` is `None` when no encoder is configured: no drawer or fact
    /// is encoded and the retired-fact sweep does not run. `limit` bounds the
    /// drawers, and separately the facts, per batch. Returns the units paid
    /// across both batches.
    ///
    /// The supplied encoder is wrapped in a `SpanEncoderLaneWatch` for the
    /// estate's lane, unless it already is this lane's watch
    /// (`SpanEncoderLaneState::is_watch`): a lane-fatal error from its encodings turns
    /// the lane off, and the drawer batch and the fact batch stop on that
    /// error, their debt left owed. While the lane is dead
    /// (`span_encoder_lane_dead_cause`), or when no lane can be made for
    /// `handle` (its storage is not retained), no encoder is used: the cycle
    /// runs as with `None`.
    pub fn run_span_encode_batch_with(
        &self,
        handle: &EstateHandle,
        encoder: Option<&dyn corpus_kit::encoder::SpanEncoder>,
        store: &Arc<VectorStore>,
        limit: usize,
        now_millis: i64,
    ) -> Result<i64, String> {
        let supplied = match self.span_encoder_lane_dead_cause(handle) {
            Some(_) => None,
            None => encoder.zip(self.span_encoder_lane(handle)),
        };
        // An encoder that already is this lane's watch (the handle-only cycle
        // passes `span_encoder_for_lane`'s) is used as is, never wrapped twice.
        let watch = supplied
            .as_ref()
            .filter(|(base, lane)| !lane.is_watch(*base))
            .map(|(base, lane)| crate::span_encoder_lane_watch::SpanEncoderLaneWatch { base: *base, lane: Arc::clone(lane) });
        let encoder = match &watch {
            Some(watch) => Some(watch as &dyn corpus_kit::encoder::SpanEncoder),
            None => supplied.map(|(base, _)| base),
        };
        // The estate and queue checkpoints are deferred for the batch: its span rows, bit-27
        // writes, centroid checkpoints and fact batch commit many times, and the resident's span
        // signal calls this without a duty job.
        let (estate_storage, queue, wal_pages) = self.duty_checkpoint_targets(handle);
        crate::brain::duty_queue::with_deferred_duty_checkpoints(estate_storage.as_deref(), queue.as_ref(), wal_pages,
            || self.span_encode_batch_body(handle, encoder, store, limit, now_millis))
    }

    pub(super) fn span_encode_batch_body(
        &self,
        handle: &EstateHandle,
        encoder: Option<&dyn corpus_kit::encoder::SpanEncoder>,
        store: &Arc<VectorStore>,
        limit: usize,
        now_millis: i64,
    ) -> Result<i64, String> {
        let estate = self.estate_for(handle).map_err(|e| e.to_string())?;
        let facts = match encoder {
            Some(_) => self.prepare_fact_vector_batch(handle, store, limit).map_err(|e| e.to_string())?,
            None => crate::fact_vectors::FactVectorBatchPrep::default(),
        };
        let ran = crate::brain::span_encode_duty::run_span_encode_model(estate, encoder, store, limit, facts, Some(&self.foreground_gate), now_millis)?;
        Ok(self.commit_span_encode(handle, ran, now_millis)?.0)
    }
}
