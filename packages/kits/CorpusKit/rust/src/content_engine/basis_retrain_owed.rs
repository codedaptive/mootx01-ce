// basis_retrain_owed.rs: whether a basis retrain is owed, a metadata read the
// drain finisher asks, and the growth gate it applies
// (`BASIS_RETRAIN_GROWTH_FLOOR`, `BASIS_RETRAIN_GROWTH_FRACTION`).
//
// Tests: rust/tests/basis_owed_status_tests/ and
// counts_restore_miss_retrain_tests/missing_and_pending.rs t1_owed_on_missing_row.

use super::*;

impl CorpusContentEngine {
    /// Documents a corpus must have grown by, since its bases were trained,
    /// before a caller that asks (`mootx01 drain`) retrains them: the larger of
    /// this floor and `BASIS_RETRAIN_GROWTH_FRACTION` of the trained count.
    /// The same 25 / 10% the resident's vocabulary-drift gate uses, measured
    /// here in documents because that is what the persisted basis records.
    pub const BASIS_RETRAIN_GROWTH_FLOOR: usize = 25;
    pub const BASIS_RETRAIN_GROWTH_FRACTION: f64 = 0.10;

    /// Whether a basis retrain is owed. Per trainable slot, in order: the slot
    /// has never been trained; it has no persisted basis row; it has no counts
    /// row under its current key (no growth threshold applies); the indexed
    /// corpus has grown past the retrain gate since the slot's basis was
    /// trained. A metadata read that loads neither the basis payload nor the
    /// counts blob, so it does not see an invalidation sentinel or a stale
    /// counts frame; a train attempt detects those (`restore_misses`). It
    /// retrains nothing: the drain finisher asks this and pays the
    /// retrain-basis duty when it answers true.
    pub fn basis_retrain_owed(&self) -> CorpusKitResult<bool> {
        let mut indexed_count: Option<usize> = None;
        for slot in &self.slots {
            if slot.fresh_basis_blob.is_none() {
                continue;
            }
            let digest = slot
                .basis_digest
                .lock()
                .map_err(|_| CorpusKitError::StoreUnavailable("basis digest mutex poisoned".into()))?
                .clone();
            if digest.is_empty() {
                return Ok(true); // never trained
            }
            let model_version = slot
                .handle
                .lock()
                .map_err(|_| CorpusKitError::StoreUnavailable("provider handle mutex poisoned".into()))?
                .provider()
                .model_version()
                .to_string();
            // Metadata-only read: the status poll must not load the basis
            // payload (hundreds of MB on a large estate) to learn a count.
            let Some(trained) =
                self.basis_store.trained_chunk_count(&slot.model_id, &model_version)?
            else {
                return Ok(true); // no persisted basis row
            };
            // No counts row under the current key: the next train attempt is a
            // restore miss and retrains from the corpus, so it is owed with no
            // growth threshold. Column-projected: the `counts` blob is not read.
            if !self.counts_store.has_counts_row(&slot.model_id, &model_version)? {
                return Ok(true);
            }
            let count = match indexed_count {
                Some(count) => count,
                None => {
                    // One SELECT COUNT(*), not a read of every state row.
                    let count = self.index_state.count_excluding(FEED_CURSOR_ROW_ID)?;
                    indexed_count = Some(count);
                    count
                }
            };
            let gate = Self::BASIS_RETRAIN_GROWTH_FLOOR
                .max((trained as f64 * Self::BASIS_RETRAIN_GROWTH_FRACTION).ceil() as usize);
            if count.saturating_sub(trained) >= gate {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
