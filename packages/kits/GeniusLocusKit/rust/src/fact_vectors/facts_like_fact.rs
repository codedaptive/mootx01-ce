// fact_vectors/facts_like_fact.rs — the facts that say the same thing as one fact.

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use super::scoring::{dequantise, halves, ranked, score, vector_match};
use super::storage_failure::storage_failure;
use super::{FactHalf, FactVectorMatch};

impl EstateCoordinator {
    /// The same thing said elsewhere: the fact's two stored halves, each
    /// dequantised as a probe, against every OTHER visible fact's halves;
    /// one match per fact, its best pair (probe half outer, target half
    /// inner), reporting the half of the returned fact. The fact itself is
    /// excluded. `[]` when the fact is not visible or has no rows under the
    /// active model, and for `limit == 0`.
    pub fn facts_like_fact(
        &self,
        handle: &EstateHandle,
        fact_id: &str,
        limit: usize,
    ) -> Result<Vec<FactVectorMatch>, GeniusLocusKitError> {
        let facts = self.visible_facts(handle)?;
        if limit == 0 || !facts.iter().any(|f| f.id == fact_id) {
            return Ok(Vec::new());
        }
        let Some(store) = self.vector_stores.get(handle) else { return Ok(Vec::new()) };
        let Some(model_id) = self.fact_vector_model_id(handle)? else { return Ok(Vec::new()) };
        let ids: Vec<&str> = facts.iter().map(|f| f.id.as_str()).collect();
        // Fact-keyed read: span rows here are keyed by fact id, which is not CorpusKit content and
        // never appears in corpus_index_state, so the CorpusKit tombstone filter does not apply.
        let rows = store.span_vectors(&ids, &model_id).map_err(|e| storage_failure("span_vectors", format!("{e:?}")))?;
        let probes: Vec<Vec<f32>> = halves(rows.get(fact_id).map(Vec::as_slice).unwrap_or(&[]))
            .into_iter()
            .map(|(_, row)| dequantise(row))
            .collect();
        if probes.is_empty() {
            return Ok(Vec::new());
        }

        let mut matches = Vec::new();
        for fact in facts.iter().filter(|f| f.id != fact_id) {
            let targets = halves(rows.get(&fact.id).map(Vec::as_slice).unwrap_or(&[]));
            let mut best: Option<(f32, FactHalf)> = None;
            for u in &probes {
                for (half, row) in &targets {
                    let Some(s) = score(u, row) else { continue };
                    if best.is_none_or(|(b, _)| s > b) {
                        best = Some((s, *half));
                    }
                }
            }
            if let Some((s, half)) = best {
                matches.push(vector_match(fact, s, half));
            }
        }
        Ok(ranked(matches, limit))
    }
}
