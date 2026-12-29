use synapsekit::VectorStore;

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use super::{FactVectorBatchPrep, RetiredFactSweep};
use super::storage_failure::storage_failure;

impl EstateCoordinator {
    pub(crate) fn prepare_fact_vector_batch(&self, handle: &EstateHandle, store: &VectorStore, limit: usize)
        -> Result<FactVectorBatchPrep, GeniusLocusKitError> {
        let busy = self.foreground_gate.is_busy();
        let sweep = if busy {
            RetiredFactSweep::default()
        } else {
            self.sweep_retired_fact_vectors(handle, store, limit)?
        };
        let estate = self.estate_for(handle)?;
        let cursor = self.fact_vector_cursors.borrow().get(handle).cloned();
        let mut pending = estate
            .fact_vector_debt_batch(limit, cursor.as_deref())
            .map_err(|e| storage_failure("fact_vector_debt_batch", e))?;
        if pending.is_empty() && cursor.is_some() {
            pending = estate
                .fact_vector_debt_batch(limit, None)
                .map_err(|e| storage_failure("fact_vector_debt_batch", e))?;
        }
        let gave_way = busy && !pending.is_empty();
        Ok(FactVectorBatchPrep { reclaimed: sweep.reclaimed, swept_failed: sweep.failed, pending, limit, gave_way })
    }

    fn sweep_retired_fact_vectors(&self, handle: &EstateHandle, store: &VectorStore, limit: usize)
        -> Result<RetiredFactSweep, GeniusLocusKitError> {
        let sweep_cursor = self.retired_fact_sweep_cursors.borrow().get(handle).cloned();
        let mut sweep = self.reclaim_retired_fact_vectors(handle, store, limit, sweep_cursor.as_deref())?;
        if sweep.read == 0 && sweep_cursor.is_some() {
            sweep = self.reclaim_retired_fact_vectors(handle, store, limit, None)?;
        }
        let mut cursors = self.retired_fact_sweep_cursors.borrow_mut();
        match sweep.last_id.clone() {
            Some(last) if sweep.read >= limit => {
                cursors.insert(*handle, last);
            }
            _ => {
                cursors.remove(handle);
            }
        }
        Ok(sweep)
    }
}
