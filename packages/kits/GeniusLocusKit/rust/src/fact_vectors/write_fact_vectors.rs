use corpus_kit::encoder::EncoderModelSpec;
use locus_kit::kg_fact::KGFact;
use synapsekit::VectorStore;

use crate::brain::foreground_gate::ForegroundGate;
use crate::brain::span_encode_duty::WRITE_CHUNK_DRAWERS;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use super::encode_fact_halves::FactHalves;
use super::fact_vector_inputs::fact_vector_inputs;
use super::fact_vector_writes::FactVectorWrites;
use super::fact_write_chunk_probe::fact_write_gives_way;

impl EstateCoordinator {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn write_fact_vectors(
        &self,
        handle: &EstateHandle,
        facts: &[KGFact],
        halves: FactHalves,
        spec: &EncoderModelSpec,
        store: &VectorStore,
        gate: Option<&ForegroundGate>,
        now: i64,
    ) -> Result<FactVectorWrites, GeniusLocusKitError> {
        let mut writes = FactVectorWrites::default();
        if halves.is_empty() {
            return Ok(writes);
        }
        let estate = self.estate_for(handle)?;
        for (index, (fact, vectors)) in facts.iter().zip(halves).enumerate() {
            if index % WRITE_CHUNK_DRAWERS == 0 && fact_write_gives_way(gate) {
                writes.gave_way = true;
                break;
            }
            let written = vectors.and_then(|vectors| {
                store
                    .write_span_vectors(&fact.id, &spec.model_id, &spec.model_version, &fact_vector_inputs(fact, &vectors), now)
                    .map_err(|e| format!("{e:?}"))?;
                estate.set_fact_vectors_indexed(&fact.id, true).map_err(|e| e.to_string())
            });
            match written {
                Ok(_) => {
                    writes.encoded += 1;
                    self.reclaim_if_retired_after_write(handle, store, &fact.id);
                }
                Err(error) => {
                    writes.failed += 1;
                    eprintln!("[glk] factVectors: fact={} error: {error}", fact.id);
                }
            }
            writes.last_attempted = Some(fact.id.clone());
        }
        Ok(writes)
    }
}
