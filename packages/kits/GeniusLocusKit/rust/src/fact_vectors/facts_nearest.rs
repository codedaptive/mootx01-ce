// fact_vectors/facts_nearest.rs — every visible fact scored against a probe.

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use super::scoring::{halves, ranked, score, vector_match};
use super::storage_failure::storage_failure;
use super::{FactHalf, FactProbe, FactVectorMatch};

impl EstateCoordinator {
    /// Every visible fact scored against `probe` by the best of its two
    /// halves, best first (module header: scoring and order). A `Text` probe
    /// is encoded with the registered span encoder's `encode_query` (watched,
    /// so a lane-fatal error turns the span-encoder lane off and is
    /// returned); with no encoder registered, or the lane dead for this open,
    /// a `Text` probe returns `[]`. A fact without rows
    /// under the active model (still owed its vectors) is absent. Returns
    /// `[]` for `limit == 0`, or when the estate has no vector store or no
    /// active encoder model.
    ///
    /// Errors: `EstateNotOpen` for a stale handle; storage and encoder errors
    /// as `UnderlyingEstateFailure`.
    pub fn facts_nearest(
        &self,
        handle: &EstateHandle,
        probe: &FactProbe,
        limit: usize,
    ) -> Result<Vec<FactVectorMatch>, GeniusLocusKitError> {
        let facts = self.visible_facts(handle)?;
        if limit == 0 || facts.is_empty() {
            return Ok(Vec::new());
        }
        let Some(store) = self.vector_stores.get(handle) else { return Ok(Vec::new()) };
        let Some(model_id) = self.fact_vector_model_id(handle)? else { return Ok(Vec::new()) };
        let u: Vec<f32> = match probe {
            FactProbe::Vector(vector) => vector.clone(),
            FactProbe::Text(text) => {
                if self.span_encoder_lane_dead_cause(handle).is_some() { return Ok(Vec::new()) }
                let Some(encoder) = self.span_encoders.get(handle) else { return Ok(Vec::new()) };
                encoder.encode_query(text).map_err(|e| storage_failure("encode_query", e))?
            }
        };
        let ids: Vec<&str> = facts.iter().map(|f| f.id.as_str()).collect();
        // Fact-keyed read: span rows here are keyed by fact id, which is not CorpusKit content and
        // never appears in corpus_index_state, so the CorpusKit tombstone filter does not apply.
        let rows = store.span_vectors(&ids, &model_id).map_err(|e| storage_failure("span_vectors", format!("{e:?}")))?;
        let mut matches = Vec::new();
        for fact in &facts {
            let mut best: Option<(f32, FactHalf)> = None;
            for (half, row) in halves(rows.get(&fact.id).map(Vec::as_slice).unwrap_or(&[])) {
                let Some(s) = score(&u, row) else { continue };
                if best.is_none_or(|(b, _)| s > b) {
                    best = Some((s, half));
                }
            }
            if let Some((s, half)) = best {
                matches.push(vector_match(fact, s, half));
            }
        }
        Ok(ranked(matches, limit))
    }
}
