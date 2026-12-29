// reduction_signals/wikidata_adjacency_provider_for_qid_closure_adjacency.rs
//
// `WikidataAdjacencyProvider` for `QIDClosureAdjacency`.

use super::QIDClosureAdjacency;

impl substrate_ml::lattice_distance::WikidataAdjacencyProvider for QIDClosureAdjacency {
    fn neighbors(&self, qid: u64) -> std::collections::HashSet<u64> {
        lattice_lib::qid_closure::neighbors(&format!("Q{qid}"))
            .iter()
            .map(|q| lattice_lib::qid_closure::qid_int(q))
            .collect()
    }
}
