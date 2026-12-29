// first_ingest_train_if_needed.rs: the first-ingest auto-train, which trains a
// slot with no persisted basis once, and its batch-drain entry
// (`batch_train_if_needed`). Growth retrains belong to the young-basis settle.

use super::*;

impl CorpusContentEngine {
    /// First-ingest auto-train (standalone UX): a slot with no persisted basis
    /// trains ONCE via the BOUNDED streaming trainer; growth retrains belong to
    /// `settle_young_basis_if_grown`. Outside a pass it waits for the reindex
    /// pass gate and asks again holding it, since the pass it waited on may
    /// have trained the slot. Inside a pass (`pass_held`) it trains ungated:
    /// the gate is not re-entrant. A settle's pass passes its `only_models`, so
    /// only an untrained slot among them is considered and trained.
    pub(super) fn first_ingest_train_if_needed(
        &self,
        now_millis: i64,
        pass_held: bool,
        only_models: Option<&[String]>,
    ) -> CorpusKitResult<()> {
        let any_untrained = || {
            self.slots.iter().any(|slot| {
                slot.fresh_basis_blob.is_some()
                    && only_models.map_or(true, |only| only.contains(&slot.model_id))
                    && slot.basis_digest.lock().unwrap().is_empty()
            })
        };
        if !any_untrained() {
            return Ok(());
        }
        let _pass = (!pass_held).then(|| self.lock_reindex_pass());
        if any_untrained() {
            self.train_trainable_slots_impl(now_millis, false, None, None, None, only_models)?;
        }
        Ok(())
    }

    /// First-ingest auto-train for the batch drain path.
    ///
    /// Called from `drain_claimed_batch` ONCE per batch, before per-document
    /// work, so the batch's documents embed under SOME basis. Growth handling
    /// lives in `settle_young_basis_if_grown` (the post-ingest settle seam,
    /// which retrains through the reindex pass and its shadow publish), which
    /// runs after ingest commits and therefore covers the batch's own
    /// documents — something a pre-batch check never could.
    pub(crate) fn batch_train_if_needed(&self, now_millis: i64) -> CorpusKitResult<()> {
        self.first_ingest_train_if_needed(now_millis, false, None)
    }
}
