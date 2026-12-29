// fact_vectors/memories_for_facts_at.rs — the memories that state each of several facts, at the caller's instant.

use std::collections::HashMap;

use synapsekit::SpanVectorRow;

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use super::scoring::{dequantise, halves, rank_order, score};
use super::storage_failure::storage_failure;
use super::{FactHalf, FactMemoryMatch};

impl EstateCoordinator {
    /// The memories that state each of several facts, in ONE pass over the
    /// drawers: the visible span-indexed drawer set and its span rows are
    /// read once (the span store's chunks of 900 ids), and every requested
    /// fact's two halves are scored against every drawer's spans. Per fact,
    /// exactly what `memories_for_fact_at` returns for it: one match per drawer,
    /// its best pair (fact half outer, span index inner, strictly greater
    /// replaces), best first, ties by drawer id, the first `limit`.
    ///
    /// Keyed by fact id. A fact that is not visible, or has no rows under the
    /// active model, is absent; so is every fact for `limit == 0`. Repeated
    /// ids are read once. This is the read the scoped recall's fact-match
    /// stage uses for all its seed facts, so the drawer scan is paid once per
    /// recall rather than once per seed fact.
    ///
    /// `now` (epoch milliseconds) is the caller's instant, passed to the
    /// drawer recall, which stamps it only on trace rows; this read writes none.
    ///
    /// Errors: `EstateNotOpen` for a stale handle; `UnderlyingEstateFailure`
    /// when the drawer read degraded (a partial drawer set is never scored).
    pub fn memories_for_facts_at(
        &self,
        handle: &EstateHandle,
        fact_ids: &[&str],
        limit: usize,
        now: i64,
    ) -> Result<HashMap<String, Vec<FactMemoryMatch>>, GeniusLocusKitError> {
        let facts = self.visible_facts(handle)?;
        let visible: std::collections::HashSet<&str> = facts.iter().map(|f| f.id.as_str()).collect();
        let mut seen_ids: std::collections::HashSet<&str> = std::collections::HashSet::new();
        let wanted: Vec<&str> =
            fact_ids.iter().copied().filter(|id| visible.contains(id) && seen_ids.insert(id)).collect();
        if limit == 0 || wanted.is_empty() {
            return Ok(HashMap::new());
        }
        let Some(store) = self.vector_stores.get(handle) else { return Ok(HashMap::new()) };
        let Some(model_id) = self.fact_vector_model_id(handle)? else { return Ok(HashMap::new()) };
        // Fact-keyed read: span rows here are keyed by fact id, which is not CorpusKit content and
        // never appears in corpus_index_state, so the CorpusKit tombstone filter does not apply.
        let fact_rows = store
            .span_vectors(&wanted, &model_id)
            .map_err(|e| storage_failure("span_vectors", format!("{e:?}")))?;
        let probe_sets: Vec<(&str, Vec<(FactHalf, Vec<f32>)>)> = wanted
            .iter()
            .filter_map(|id| {
                let probes: Vec<(FactHalf, Vec<f32>)> =
                    halves(fact_rows.get(*id).map(Vec::as_slice).unwrap_or(&[]))
                        .into_iter()
                        .map(|(half, row)| (half, dequantise(row)))
                        .collect();
                (!probes.is_empty()).then_some((*id, probes))
            })
            .collect();
        if probe_sets.is_empty() {
            return Ok(HashMap::new());
        }

        let drawer_ids = self.span_indexed_readable_drawer_ids(handle, Vec::new(), now)?;
        let id_refs: Vec<&str> = drawer_ids.iter().map(String::as_str).collect();
        let spans = store.span_vectors(&id_refs, &model_id).map_err(|e| storage_failure("span_vectors", format!("{e:?}")))?;
        let mut matches: Vec<Vec<FactMemoryMatch>> = vec![Vec::new(); probe_sets.len()];
        for drawer_id in &drawer_ids {
            let mut rows: Vec<&SpanVectorRow> = spans.get(drawer_id).map(|r| r.iter().collect()).unwrap_or_default();
            if rows.is_empty() {
                continue;
            }
            rows.sort_by_key(|row| row.index);
            for (slot, (_, probes)) in probe_sets.iter().enumerate() {
                let mut best: Option<FactMemoryMatch> = None;
                for (half, u) in probes {
                    for row in &rows {
                        let Some(s) = score(u, row) else { continue };
                        if best.as_ref().is_none_or(|b| s > b.score) {
                            best = Some(FactMemoryMatch {
                                drawer_id: drawer_id.clone(),
                                score: s,
                                half: *half,
                                span_index: row.index,
                            });
                        }
                    }
                }
                if let Some(best) = best {
                    matches[slot].push(best);
                }
            }
        }
        let mut result: HashMap<String, Vec<FactMemoryMatch>> = HashMap::new();
        for ((fact_id, _), mut list) in probe_sets.iter().zip(matches) {
            list.sort_by(|a, b| rank_order(a.score, &a.drawer_id, b.score, &b.drawer_id));
            list.truncate(limit);
            result.insert((*fact_id).to_string(), list);
        }
        Ok(result)
    }
}
