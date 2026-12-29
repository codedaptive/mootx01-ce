// fact_vectors/inline_write.rs — the inline fact-vector write at filing, and the deferral that
// batches it during a bulk import.

use locus_kit::kg_fact::KGFact;

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use super::fact_vector_texts;
use super::fact_vector_inputs::fact_vector_inputs;

impl EstateCoordinator {
    /// Encode and write `fact`'s two vectors inline at filing, then set its
    /// bit 14. Runs only when the estate has a registered span encoder, its
    /// span-encoder lane is live for this open, and a vector store;
    /// otherwise the fact simply owes its vectors. Never fails: filing never
    /// fails because of vectors, so an encode or write error is logged and
    /// the fact stays owed for the duty to pay. The registered encoder is
    /// watched, so a lane-fatal error here turns the lane off.
    pub(crate) fn write_fact_vectors_inline(&self, handle: &EstateHandle, fact: &KGFact, now: i64) {
        // Inside a deferral (a bulk import's relationship pass) the fact keeps its debt; the
        // outermost `end_deferred_fact_vectors` pays it in encoder batches.
        if self.deferred_fact_vectors.borrow().get(handle).is_some_and(|depth| *depth > 0) { return; }
        if self.span_encoder_lane_dead_cause(handle).is_some() { return; }
        let (Some(encoder), Some(store)) = (self.span_encoders.get(handle), self.vector_stores.get(handle))
        else {
            return;
        };
        let texts = fact_vector_texts(fact);
        let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
        let result = encoder
            .encode_spans(&refs)
            .map_err(|e| e.to_string())
            .and_then(|vectors| {
                if vectors.len() != 2 {
                    return Err(format!("encoder returned {} vectors for 2 halves", vectors.len()));
                }
                let spec = encoder.spec();
                store
                    .write_span_vectors(
                        &fact.id,
                        &spec.model_id,
                        &spec.model_version,
                        &fact_vector_inputs(fact, &vectors),
                        now,
                    )
                    .map_err(|e| format!("{e:?}"))
            })
            .and_then(|()| {
                self.estate_for(handle)
                    .map_err(|e| e.to_string())?
                    .set_fact_vectors_indexed(&fact.id, true)
                    .map(|_| ())
                    .map_err(|e| e.to_string())
            });
        if let Err(error) = result {
            eprintln!("[glk] factVectors: inline encode of fact={} failed ({error}) — left owed", fact.id);
            return;
        }
        self.reclaim_if_retired_after_write(handle, store, &fact.id);
    }

    /// Open a deferral of inline fact vectors for `handle`: until the matching
    /// `end_deferred_fact_vectors`, a filed fact is stored with its vector debt set (bit 14 clear)
    /// instead of being encoded alone. A bulk import files thousands of facts in a row, and one
    /// encoder call per fact would run the accelerator at batch size one. Deferrals nest. A handle
    /// not in the registry returns `EstateNotOpen` before the deferral is opened.
    pub fn begin_deferred_fact_vectors(&self, handle: &EstateHandle) -> Result<(), GeniusLocusKitError> {
        self.estate_for(handle)?;
        *self.deferred_fact_vectors.borrow_mut().entry(*handle).or_insert(0) += 1;
        Ok(())
    }
}
