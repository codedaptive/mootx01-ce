// fact_vectors/facts_for_memory_at.rs — the facts a memory supports, at the caller's instant.

use locus_kit::filter::Filter;
use synapsekit::SpanVectorRow;

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use super::scoring::{dequantise, halves, ranked, score, vector_match};
use super::storage_failure::storage_failure;
use super::{FactHalf, FactVectorMatch};

impl EstateCoordinator {
    /// The facts a memory supports: the drawer's span rows, each dequantised
    /// as a probe, against every visible fact's two halves; one match per
    /// fact, its best pair (pairs visited fact-half-major, see the module
    /// header), reporting the fact half. `[]` when the drawer is not visible,
    /// its bit 27 is clear, it has no span rows under the active model, and
    /// for `limit == 0`.
    ///
    /// This is the WEAKER direction of the relation: a memory's spans are
    /// windows of running text scored against a fact's short halves, so a
    /// span that merely mentions the subject can score a fact the memory
    /// does not assert. Prefer `memories_for_fact_at` when the fact is known.
    ///
    /// `now` (epoch milliseconds) is the caller's instant, passed to the
    /// drawer recall, which stamps it only on trace rows; this read writes none.
    ///
    /// Errors: `EstateNotOpen` for a stale handle; `UnderlyingEstateFailure`
    /// when the drawer read degraded.
    pub fn facts_for_memory_at(
        &self,
        handle: &EstateHandle,
        drawer_id: &str,
        limit: usize,
        now: i64,
    ) -> Result<Vec<FactVectorMatch>, GeniusLocusKitError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let Some(store) = self.vector_stores.get(handle) else { return Ok(Vec::new()) };
        let Some(model_id) = self.fact_vector_model_id(handle)? else { return Ok(Vec::new()) };
        let readable = self
            .span_indexed_readable_drawer_ids(handle, vec![Filter::IdIn(vec![drawer_id.to_string()])], now)?;
        if !readable.iter().any(|id| id == drawer_id) {
            return Ok(Vec::new());
        }
        let drawer_rows = store
            .span_vectors(&[drawer_id], &model_id)
            .map_err(|e| storage_failure("span_vectors", format!("{e:?}")))?;
        let mut sorted: Vec<&SpanVectorRow> =
            drawer_rows.get(drawer_id).map(|r| r.iter().collect()).unwrap_or_default();
        sorted.sort_by_key(|row| row.index);
        let probes: Vec<Vec<f32>> = sorted.into_iter().map(dequantise).collect();
        if probes.is_empty() {
            return Ok(Vec::new());
        }

        let facts = self.visible_facts(handle)?;
        let ids: Vec<&str> = facts.iter().map(|f| f.id.as_str()).collect();
        // Fact-keyed read: span rows here are keyed by fact id, which is not CorpusKit content and
        // never appears in corpus_index_state, so the CorpusKit tombstone filter does not apply.
        let rows = store.span_vectors(&ids, &model_id).map_err(|e| storage_failure("span_vectors", format!("{e:?}")))?;
        let mut matches = Vec::new();
        for fact in &facts {
            let mut best: Option<(f32, FactHalf)> = None;
            for (half, row) in halves(rows.get(&fact.id).map(Vec::as_slice).unwrap_or(&[])) {
                for u in &probes {
                    let Some(s) = score(u, row) else { continue };
                    if best.is_none_or(|(b, _)| s > b) {
                        best = Some((s, half));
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
