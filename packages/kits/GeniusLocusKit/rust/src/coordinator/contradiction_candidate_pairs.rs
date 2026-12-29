//! `EstateCoordinator::contradiction_candidate_pairs`: The candidate-generation half of the lexical
//! contradiction surfaces — the single retrieval pass shared by `hunt_contradictions` and
//! `tiered_contradiction_search` (probe sampling stays with the callers, which own the store-absent
//! / no-probe early reporting; the LANES live here so there is exactly one implementation of them).
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    /// The candidate-generation half of the lexical contradiction
    /// surfaces — the single retrieval pass shared by
    /// `hunt_contradictions` and `tiered_contradiction_search` (probe
    /// sampling stays with the callers, which own the store-absent /
    /// no-probe early reporting; the LANES live here so there is
    /// exactly one implementation of them). Runs ONCE per caller — the
    /// tiered search's tier-2 and tier-3 lanes both consume this one
    /// pass, never two passes over the estate.
    ///
    /// Returns canonicalized (min, max) drawer-ID pairs, within-pass
    /// deduplicated. Order follows probe/lane iteration; consumers
    /// that need a stable order must sort on their own key — the
    /// tiered search ranks on (score, pair_key) for exactly this
    /// reason.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn contradiction_candidate_pairs(
        &self,
        estate: &locus_kit::estate::Estate,
        vector_store: &Arc<VectorStore>,
        live: &crate::live_content_filter::LiveContentFilter,
        probe_ids: &[String],
        drawers_by_id: &std::collections::HashMap<&str, &locus_kit::drawer::Drawer>,
        model_id: &str,
        proximity_threshold: i32,
        corpus: Option<&Arc<CorpusContentEngine>>,
        chest_mates_on: bool,
    ) -> Vec<(String, String)> {
        let pair_key = |a: &str, b: &str| -> String {
            if a < b { format!("{}||{}", a, b) } else { format!("{}||{}", b, a) }
        };

        // kNN candidate mining, canonical-pair deduplicated.
        //
        // Lane 1 — drawer-keyed rows under the caller's `model_id`. Rows
        // whose item is not in this lane fail `get_vector` and fall through.
        let mut candidate_pairs: Vec<(String, String)> = Vec::new();
        let mut seen_pairs: std::collections::HashSet<String> =
            std::collections::HashSet::new();
        for probe_id in probe_ids {
            let probe_engram = match vector_store.get_vector(probe_id, model_id) {
                Ok(Some(e)) => e,
                _ => continue,
            };
            let matches = match live.nearest(
                vector_store, &probe_engram, model_id, 5, synapsekit::engine::metric::DenseMetric::HAMMING,
            ) {
                Ok(m) => m,
                Err(_) => continue,
            };
            for m in matches {
                if m.item_id == *probe_id || m.distance > proximity_threshold {
                    continue;
                }
                let key = pair_key(probe_id, &m.item_id);
                if !seen_pairs.insert(key) {
                    continue;
                }
                let (a, b) = if *probe_id < m.item_id {
                    (probe_id.clone(), m.item_id.clone())
                } else {
                    (m.item_id.clone(), probe_id.clone())
                };
                candidate_pairs.push((a, b));
            }
        }

        // Lane 2 — the corpus lane. Production corpus rows are keyed by Drawer
        // ID under the corpus provider's model_id, so lane 1's `get_vector`
        // (run under the caller's `model_id`) misses them whenever the two differ.
        // Candidate generation here is LEXICAL, via the corpus's persistent BM25
        // inverted index — NOT vectors. A contradiction is two statements about
        // the same thing that disagree; "about the same thing" is what BM25
        // answers cheaply (sub-linear WAND/BMW over posting lists), and it is
        // the same shared-term similarity the conflict-cue screen keys on. A
        // kNN corpus lane does not work at estate scale: the binary SimHash space
        // is degenerate (109k estate: 748 chunks within Hamming ≤ 2, true twin
        // at rank #399) and a whole-partition float scan is ~3 s/probe. BM25
        // returns SOURCE (drawer) IDs directly. `seen_pairs` keys on drawer IDs,
        // so all enabled lanes dedupe together, including chest-mates when on.
        if let Some(corpus) = corpus {
            // Vector item IDs ARE Drawer IDs: the probe IDs are the probe
            // drawers directly, with no chunk-to-drawer remap.
            let mut probe_drawer_ids: Vec<String> = probe_ids.to_vec();
            probe_drawer_ids.sort();
            probe_drawer_ids.dedup();
            for pd_id in &probe_drawer_ids {
                let pd = match drawers_by_id.get(pd_id.as_str()) {
                    Some(d) => *d,
                    None => continue,
                };
                if pd.content.is_empty() {
                    continue;
                }
                // Cap the query length so per-probe cost is independent of body size.
                let query: String = pd
                    .content
                    .chars()
                    .take(HUNT_BM25_QUERY_CHAR_LIMIT)
                    .collect();
                // Skip failed probes, matching Swift GeniusLocusKit+contradictionCandidatePairs.swift's BM25 `try?` guard.
                let Ok(hits) = corpus.bm25_top_k_by_source(&query, HUNT_BM25_CANDIDATE_K) else { continue };
                for (source_id, _score) in hits {
                    if source_id == *pd_id {
                        continue;
                    }
                    let key = pair_key(pd_id, &source_id);
                    if !seen_pairs.insert(key) {
                        continue;
                    }
                    let (a, b) = if *pd_id < source_id {
                        (pd_id.clone(), source_id)
                    } else {
                        (source_id, pd_id.clone())
                    };
                    candidate_pairs.push((a, b));
                }
            }
        }

        // Lane 3 — chest-mates (ADR-027 D2), behind the estate preference
        // `chest_contradiction_candidates` (default off). Each probe drawer is
        // paired with every live drawer of its own container: two drawers in
        // one chest already share content, which is where value divergence
        // and negation sit. Bounded at the chest capacity per probe; the
        // canonical-pair deduplication above applies unchanged. `chest_mates_on`
        // is the caller's `chest_mates_lane_on`.
        if chest_mates_on {
            let mut seen_containers: std::collections::HashSet<String> = std::collections::HashSet::new();
            let mut probe_drawer_ids: Vec<&str> = probe_ids.iter().map(String::as_str).collect();
            probe_drawer_ids.sort();
            probe_drawer_ids.dedup();
            for pd_id in &probe_drawer_ids {
                let Some(probe) = drawers_by_id.get(pd_id) else { continue };
                if !seen_containers.insert(probe.parent_node_id.clone()) {
                    continue;
                }
                let Ok(mates) = estate.drawers_in_container(&probe.parent_node_id) else { continue };
                // Every probe in this container pairs with every mate; probes
                // sharing a container are covered by the one read.
                for p_id in &probe_drawer_ids {
                    let Some(p) = drawers_by_id.get(p_id) else { continue };
                    if p.parent_node_id != probe.parent_node_id {
                        continue;
                    }
                    for mate in &mates {
                        if mate.id == p.id {
                            continue;
                        }
                        let key = pair_key(&p.id, &mate.id);
                        if !seen_pairs.insert(key) {
                            continue;
                        }
                        let (a, b) = if p.id < mate.id { (p.id.clone(), mate.id.clone()) } else { (mate.id.clone(), p.id.clone()) };
                        candidate_pairs.push((a, b));
                    }
                }
            }
        }

        candidate_pairs
    }
}
