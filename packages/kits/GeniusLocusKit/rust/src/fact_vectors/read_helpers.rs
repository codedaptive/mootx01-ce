// fact_vectors/read_helpers.rs — the visible-fact, model and readable-drawer reads the fact reads
// share.

use std::sync::Arc;

use locus_kit::encoder_model_store::EncoderModelStore;
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::kg_fact::KGFact;

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError, VerbDispatchError};
use crate::handle::EstateHandle;
use super::storage_failure::storage_failure;

impl EstateCoordinator {
    /// The visible facts: the `recall_kg_facts` set (active facts). A stale
    /// or quiesced handle keeps its own error; any other failure is an
    /// underlying estate failure.
    pub(super) fn visible_facts(&self, handle: &EstateHandle) -> Result<Vec<KGFact>, GeniusLocusKitError> {
        self.recall_kg_facts(handle).map_err(|e| match e {
            VerbDispatchError::EstateNotOpen { estate_uuid } => GeniusLocusKitError::EstateNotOpen { estate_uuid },
            VerbDispatchError::EstateQuiesced { estate_uuid } => GeniusLocusKitError::EstateQuiesced { estate_uuid },
            other => storage_failure("recall_kg_facts", other),
        })
    }

    /// The model whose span rows the fact reads use: the registered span
    /// encoder's, else the estate's active `encoder_models` row, else `None`.
    pub(super) fn fact_vector_model_id(&self, handle: &EstateHandle) -> Result<Option<String>, GeniusLocusKitError> {
        if let Some(encoder) = self.span_encoders.get(handle) {
            return Ok(Some(encoder.spec().model_id.clone()));
        }
        let Some(storage) = self.storages.get(handle) else { return Ok(None) };
        EncoderModelStore::new(Arc::clone(storage))
            .active()
            .map(|row| row.map(|row| row.model_id))
            .map_err(|e| storage_failure("encoder_models active", e))
    }

    /// Ids of the drawers the estate's default recall returns for `filter`
    /// (currently believed, default sensitivity ceiling) whose bit 27 is set,
    /// in recall order, each once, without the drawers CorpusKit has tombstoned.
    /// The read is LocusKit's own recall at
    /// bitmap hydration with an unbounded limit, so every visible drawer is
    /// considered; a degraded read fails rather than score a partial set.
    /// `now` (epoch milliseconds) is the caller's instant, passed to the recall.
    pub(super) fn span_indexed_readable_drawer_ids(
        &self,
        handle: &EstateHandle,
        filter: Vec<Filter>,
        now: i64,
    ) -> Result<Vec<String>, GeniusLocusKitError> {
        let estate = self.estate_for(handle)?;
        let mut frame = RecallFrame::new(filter);
        frame.hydration_level = HydrationLevel::BitmapOnly;
        // Unbounded: `i64::MAX` rather than `usize::MAX` so a backend that
        // renders the limit as a signed SQL literal still reads "no limit".
        frame.limit = Some(i64::MAX as usize);
        // The caller's instant, read once at its verb boundary, so the recall
        // reads no clock of its own.
        let (drawers, degraded) = estate.recall(frame, now).collect_all_with_degraded();
        if !degraded.is_empty() {
            return Err(GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("fact read: drawer recall degraded ({})", degraded.join(", ")),
            });
        }
        let mut seen = std::collections::HashSet::new();
        let ids: Vec<String> = drawers
            .into_iter()
            .filter(|d| d.is_span_indexed() && seen.insert(d.id.clone()))
            .map(|d| d.id)
            .collect();
        // Both callers read drawer span rows keyed by these ids (the batch read and the
        // readable gate), so CorpusKit-tombstoned drawers leave here, before either caller reads.
        self.live_content_filter(handle).live_ids(ids).map_err(|e| storage_failure("tombstone read", e))
    }
}
