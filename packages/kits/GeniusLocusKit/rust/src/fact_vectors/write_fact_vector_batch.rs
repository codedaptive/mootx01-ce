use corpus_kit::encoder::EncoderModelSpec;
use synapsekit::VectorStore;

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use super::encode_fact_halves::FactHalves;
use super::fact_vector_writes::FactVectorWrites;
use super::{FactVectorBatchPrep, FactVectorBatchResult};

impl EstateCoordinator {
    pub(crate) fn write_fact_vector_batch(
        &self,
        handle: &EstateHandle,
        prep: FactVectorBatchPrep,
        encoded: Option<(FactHalves, EncoderModelSpec)>,
        store: &VectorStore,
        now: i64,
    ) -> Result<FactVectorBatchResult, GeniusLocusKitError> {
        let Some((halves, spec)) = encoded else {
            return Ok(FactVectorBatchResult {
                encoded: 0,
                reclaimed: prep.reclaimed,
                failed: prep.swept_failed,
                gave_way: prep.gave_way,
            });
        };
        let writes = self.write_fact_vectors(handle, &prep.pending, halves, &spec, store, Some(&self.foreground_gate), now)?;
        self.move_fact_vector_cursor(handle, &prep, &writes);
        Ok(FactVectorBatchResult {
            encoded: writes.encoded,
            reclaimed: prep.reclaimed,
            failed: prep.swept_failed + writes.failed,
            gave_way: prep.gave_way || writes.gave_way,
        })
    }

    fn move_fact_vector_cursor(&self, handle: &EstateHandle, prep: &FactVectorBatchPrep, writes: &FactVectorWrites) {
        let mut cursors = self.fact_vector_cursors.borrow_mut();
        let Some(last) = prep.pending.last() else {
            cursors.remove(handle);
            return;
        };
        match &writes.last_attempted {
            Some(attempted) if *attempted == last.id && prep.pending.len() < prep.limit => {
                cursors.remove(handle);
            }
            Some(attempted) => {
                cursors.insert(*handle, attempted.clone());
            }
            None => {}
        }
    }
}
