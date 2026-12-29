//! `EstateCoordinator::encode_unqueued_owed`: How many drawers are owed an index that neither index
//! state nor a queue job covers: the visible, non-empty drawers, minus the content the Corpus has
//! indexed, minus the jobs still pending or claimed, minus the records the drain gave up on
//! (`ingest_blocked_owed`, reported on its own lane).

use super::*;

impl EstateCoordinator {
    /// How many drawers are owed an index that neither index state nor a queue
    /// job covers: the visible, non-empty drawers, minus the content the
    /// Corpus has indexed, minus the jobs still pending or claimed, minus the
    /// records the drain gave up on (`ingest_blocked_owed`, reported on its own
    /// lane). Three counts and no row reads: a cheap aggregate that is
    /// non-zero exactly when some drawer would be left unindexed with nothing
    /// queued to index it; `sweep_reindex_missing` is what queues them.
    /// Clamped at zero (the drawer count excludes restricted and secret
    /// drawers the Corpus may still index). A handle not in the registry
    /// (closed, never opened, or mid-close) or with no Corpus registered
    /// answers `Ok(0)` without throwing, and neither counts a call nor touches
    /// the status cache. The registry is checked first because `close` drops
    /// the Corpus after the registry entry. Its reader in this kit is
    /// `drain_statuses_at` (through `encode_unqueued_owed_for_status`), which
    /// refuses such a handle with `EstateNotOpen` first; the mootx01 drain
    /// command reads it directly and gets `Ok(0)` for a stale handle.
    pub fn encode_unqueued_owed(
        &self,
        handle: &EstateHandle,
    ) -> Result<usize, GeniusLocusKitError> {
        let (true, Some(corpus)) = (self.registry.contains_key(handle), self.corpus_kits.get(handle))
        else {
            return Ok(0);
        };
        let underlying = |what: &str, e: String| GeniusLocusKitError::UnderlyingEstateFailure {
            reason: format!("{what}: {e}"),
        };
        self.owed_count_calls.set(self.owed_count_calls.get() + 1);
        let eligible = self
            .estate_for(handle)?
            .count_status_drawers()
            .map_err(|e| underlying("drawer count", e.to_string()))?
            .subject_eligible;
        let indexed = corpus.count().map_err(|e| underlying("corpus count", e.to_string()))?;
        let (pending, in_flight) = corpus
            .ingest_queue_depth()
            .map_err(|e| underlying("corpus ingest depth", e.to_string()))?;
        let blocked = corpus
            .ingest_blocked_owed()
            .map_err(|e| underlying("corpus blocked owed", e.to_string()))?;
        let owed = eligible.saturating_sub(indexed + pending + in_flight + blocked);
        // Every full computation refreshes the status cache, so a caller that
        // asked for the exact count never leaves a staler figure behind.
        self.encode_owed_cache.borrow_mut().insert(
            *handle,
            EncodeOwedCacheEntry {
                value: owed,
                computed_at: (self.owed_clock)(),
                indexed,
                blocked,
            },
        );
        Ok(owed)
    }
}
