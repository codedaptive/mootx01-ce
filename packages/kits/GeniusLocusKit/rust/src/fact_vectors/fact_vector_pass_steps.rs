// fact_vectors/fact_vector_pass_steps.rs — the three steps of the paged fact pass.

use crate::brain::duty_queue::DutyKind;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use super::{FactVectorPage, RetiredFactSweepPage};
use super::storage_failure::storage_failure;

impl EstateCoordinator {
    /// Step one of the paged fact pass: `EstateNotOpen` for a handle not open; loads no encoder.
    pub fn prepare_fact_vector_pass(&mut self, handle: &EstateHandle) -> Result<(), GeniusLocusKitError> {
        self.estate_for(handle)?;
        Ok(())
    }

    /// Step two of the paged fact pass, repeated until `next_cursor` is
    /// `None`: up to `encoder_batch` retired holders, read in id order after
    /// `after_fact_id`, have their rows deleted
    /// (`reclaim_retired_fact_vectors`). A holder whose delete fails keeps
    /// its bit for the duty; the cursor moves past it so it does not hold
    /// back the holders behind it. A handle not in the registry returns
    /// `EstateNotOpen` first; an open estate with no vector store, or with
    /// the span-encode lane off: an empty page with no cursor and no reads.
    pub fn sweep_retired_fact_vector_page(
        &self,
        handle: &EstateHandle,
        after_fact_id: Option<&str>,
    ) -> Result<RetiredFactSweepPage, GeniusLocusKitError> {
        self.estate_for(handle)?;
        if self.span_encode_lane_off_reason(handle).is_some() {
            return Ok(RetiredFactSweepPage::default());
        }
        let Some(store) = self.vector_stores.get(handle).cloned() else {
            return Ok(RetiredFactSweepPage::default());
        };
        let limit = self.provisioned_encoder_batch(handle);
        let sweep = self.reclaim_retired_fact_vectors(handle, &store, limit, after_fact_id)?;
        Ok(RetiredFactSweepPage { reclaimed: sweep.reclaimed, next_cursor: sweep.last_id })
    }

    /// Step three of the paged fact pass, repeated until `next_cursor` is
    /// `None`: up to `encoder_batch` facts owed their vectors, read in id
    /// order after `after_fact_id`, are encoded and written in one encoder
    /// call (`encode_fact_halves`, `write_fact_vectors`). A fact that fails stays owed for the
    /// duty; the cursor moves past it so it does not hold back the facts
    /// behind it. A handle not in the registry returns `EstateNotOpen` first.
    /// An open estate with no vector store, no registered encoder, or the
    /// span-encoder lane dead for this open (`span_encoder_for_lane`): an
    /// empty page with no cursor, and the facts stay owed. The encoder is used
    /// watched (`watched_span_encoder`): a lane-fatal error turns the lane
    /// off, so the page after it is empty and the pass ends. Marks the span-encode duty
    /// census dirty when the page wrote anything.
    pub fn encode_owed_fact_vector_page(
        &self,
        handle: &EstateHandle,
        after_fact_id: Option<&str>,
        now: i64,
    ) -> Result<FactVectorPage, GeniusLocusKitError> {
        let estate = self.estate_for(handle)?;
        let (Some(store), Some(encoder)) =
            // A bulk lane: the encoder on `encoder.bulk_compute_unit` (the
            // recall lane's own while the two units match).
            (self.vector_stores.get(handle).cloned(), self.span_encoder_for_lane(handle, crate::encoder_compute_units::EncoderLane::Bulk, now))
        else {
            return Ok(FactVectorPage::default());
        };
        // The recall lane's encoder may have been registered raw
        // (`register_span_encoder`): watched here, so a lane-fatal error turns
        // the lane off and the next page reads no debt.
        let encoder = self.watched_span_encoder(handle, encoder);
        let limit = self.provisioned_encoder_batch(handle);
        let page = estate
            .fact_vector_debt_batch(limit, after_fact_id)
            .map_err(|e| storage_failure("fact_vector_debt_batch", e))?;
        let Some(last) = page.last() else {
            return Ok(FactVectorPage::default());
        };
        let next_cursor = Some(last.id.clone());
        let halves = super::encode_fact_halves::encode_fact_halves(&page, encoder.as_ref(), None).0;
        let encoded = self.write_fact_vectors(handle, &page, halves, encoder.spec(), &store, None, now)?.encoded;
        if encoded > 0 {
            self.duty_batch_ran(handle, DutyKind::SpanEncode);
        }
        Ok(FactVectorPage { encoded, next_cursor })
    }
}
