// reduction_signals/qid_closure_adjacency.rs
//
// The `QIDClosureAdjacency` struct.

/// The QIDClosure-backed adjacency for §8.3's Wikidata graph distance:
/// direct P31/P279 neighbors in both directions over the pinned edge
/// artifact. Numeric Q-IDs at the SubstrateML boundary map to the closure's
/// "Q<n>" string form here.
pub struct QIDClosureAdjacency;
