use corpus_kit::encoder::SpanEncoder;
use synapsekit::VectorStore;

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use super::encode_fact_halves::encode_fact_halves;
use super::FactVectorBatchResult;

impl EstateCoordinator {
    pub fn run_fact_vector_batch(
        &self,
        handle: &EstateHandle,
        encoder: Option<&dyn SpanEncoder>,
        store: &VectorStore,
        limit: usize,
        now: i64,
    ) -> Result<FactVectorBatchResult, GeniusLocusKitError> {
        let Some(encoder) = encoder else {
            return Ok(FactVectorBatchResult::default());
        };
        let mut prep = self.prepare_fact_vector_batch(handle, store, limit)?;
        let (halves, gave_way) = encode_fact_halves(&prep.pending, encoder, Some(&self.foreground_gate));
        prep.gave_way |= gave_way;
        self.write_fact_vector_batch(handle, prep, Some((halves, encoder.spec().clone())), store, now)
    }
}
