// fact_vectors/reclaim_and_delete.rs — deletes a fact's vector rows: after a write a retire raced,
// for one fact, and for the retired-fact sweep.

use synapsekit::VectorStore;

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use super::RetiredFactSweep;
use super::storage_failure::storage_failure;

impl EstateCoordinator {
    /// The writer's half of a retire that raced the write (module header,
    /// RETIRE RACING A WRITE): called after the rows are written and bit 14
    /// set. When the fact's typed state is not Cluster A, its
    /// rows are deleted under every encoder lane and the bit cleared
    /// (`delete_fact_vectors`). The bit was set before this read, so a failed
    /// read or delete leaves the retired fact a holder for the span-encode
    /// duty's sweep. Never fails: the write itself succeeded.
    pub(crate) fn reclaim_if_retired_after_write(&self, handle: &EstateHandle, store: &VectorStore, fact_id: &str) {
        let retired = match self.recall_stores.get(handle).map(|s| s.get_kg_fact(fact_id)) {
            Some(Ok(Some(fact))) => {
                !fact.state().is_cluster_a()
            }
            Some(Ok(None)) => false,
            Some(Err(error)) => {
                eprintln!(
                    "[glk] factVectors: fact={fact_id} re-read after its write failed ({error:?}) — the bit is set, so a retire is swept"
                );
                false
            }
            None => false,
        };
        if retired {
            if let Err(error) = self.delete_fact_vectors(handle, store, fact_id) {
                eprintln!(
                    "[glk] factVectors: fact={fact_id} retired during its write; delete failed ({error:?}) — bit stays set, retried by a later sweep"
                );
            }
        }
    }

    /// Delete `fact_id`'s span rows under every encoder lane of `handle`
    /// (`encoder_lane_model_ids_strict`: every registry model plus the
    /// registered encoder), then clear its bit 14. The estate is resolved
    /// first, then the lanes. The bit is cleared only after rows were
    /// deleted under every lane the estate's encoder registry or the
    /// registered encoder names, because the retired-fact sweep selects
    /// holders on bit 14: a bit cleared while rows remain orphans them for
    /// good. Rows written under a model that neither names are outside every
    /// lane read and are not covered: they are not deleted, and the bit is
    /// cleared regardless. So this fails, leaving the bit set
    /// for the sweep to retry, when the lane read fails (the registry cannot
    /// be read, or the estate's storage is gone), when it names no lane, or
    /// on the first failed delete.
    pub(crate) fn delete_fact_vectors(
        &self,
        handle: &EstateHandle,
        store: &VectorStore,
        fact_id: &str,
    ) -> Result<(), GeniusLocusKitError> {
        let estate = self.estate_for(handle)?;
        let lanes = self.encoder_lane_model_ids_strict(handle)?;
        if lanes.is_empty() {
            return Err(GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!(
                    "delete_fact_vectors: no encoder lane is known for fact {fact_id}; bit 14 left set"
                ),
            });
        }
        for model_id in &lanes {
            store
                .delete_span_vectors(fact_id, model_id)
                .map_err(|e| storage_failure("delete_span_vectors", format!("{e:?}")))?;
        }
        estate
            .set_fact_vectors_indexed(fact_id, false)
            .map_err(|e| storage_failure("set_fact_vectors_indexed", e))?;
        Ok(())
    }

    /// The retired-fact sweep: up to `limit` retired facts still holding
    /// vectors (bit 14 set), read in id order after `after_fact_id`, have
    /// their rows deleted under every encoder lane and the bit cleared. A
    /// failed delete leaves the bit set, so a later sweep retries it. Returns
    /// the holders reclaimed and failed, how many were read, and the last id
    /// read, which the caller's cursor moves to.
    pub(crate) fn reclaim_retired_fact_vectors(
        &self,
        handle: &EstateHandle,
        store: &VectorStore,
        limit: usize,
        after_fact_id: Option<&str>,
    ) -> Result<RetiredFactSweep, GeniusLocusKitError> {
        let holders = self
            .estate_for(handle)?
            .retired_fact_vector_holders(limit, after_fact_id)
            .map_err(|e| storage_failure("retired_fact_vector_holders", e))?;
        let (read, last_id) = (holders.len(), holders.last().cloned());
        let (mut reclaimed, mut failed) = (0usize, 0usize);
        for fact_id in holders {
            match self.delete_fact_vectors(handle, store, &fact_id) {
                Ok(()) => reclaimed += 1,
                Err(error) => {
                    failed += 1;
                    eprintln!(
                        "[glk] factVectors: delete for retired fact={fact_id} failed ({error:?}) — bit stays set, retried by a later sweep"
                    );
                }
            }
        }
        Ok(RetiredFactSweep { reclaimed, failed, read, last_id })
    }
}
