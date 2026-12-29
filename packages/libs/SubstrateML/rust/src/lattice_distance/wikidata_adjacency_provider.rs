// lattice_distance/wikidata_adjacency_provider.rs
//
// `WikidataAdjacencyProvider`.

use std::collections::HashSet;

// ============================================================
// Wikidata graph distance
// ============================================================

/// Adjacency over subclass_of / instance_of / part_of.
pub trait WikidataAdjacencyProvider {
    fn neighbors(&self, qid: u64) -> HashSet<u64>;
}
