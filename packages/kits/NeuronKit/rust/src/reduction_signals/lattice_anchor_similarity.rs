// reduction_signals/lattice_anchor_similarity.rs
//
// The `lattice_anchor_similarity` function.

use super::QIDClosureAdjacency;

/// Lattice anchor similarity in `[0, 1]`: `1 − LatticeDistance` per cookbook
/// §8.3. The distance is
/// αU·UDC-tree-distance + αQ·Wikidata-graph-distance with the reference
/// alphas (0.5/0.5); the Wikidata half runs a depth-4 BFS over the pinned
/// QIDClosure P31/P279 edges (vendored, offline, deterministic). §8.3 semantics that differ from a naive
/// prefix measure, on purpose: a missing Q-ID on either side = maximally far
/// ON THAT AXIS (so identical UDC codes without Q-IDs score 0.5, not 1.0);
/// the QUERY carrying no anchor at all (no UDC code AND no Q-ID) is NEUTRAL
/// (0.5).
pub fn lattice_anchor_similarity(
    query_udc: &str,
    query_qid: &str,
    candidate_udc: &str,
    candidate_qid: &str,
) -> f64 {
    if query_udc.is_empty() && query_qid.is_empty() {
        return 0.5; // unanchored query → neutral
    }
    let distance = substrate_ml::lattice_distance::LatticeDistance::distance(
        &substrate_ml::lattice_distance::LatticeAnchorStr::new(
            query_udc, lattice_lib::qid_closure::qid_int(query_qid)),
        &substrate_ml::lattice_distance::LatticeAnchorStr::new(
            candidate_udc, lattice_lib::qid_closure::qid_int(candidate_qid)),
        &QIDClosureAdjacency,
        substrate_ml::lattice_distance::LatticeDistance::DEFAULT_ALPHA_UDC,
        substrate_ml::lattice_distance::LatticeDistance::DEFAULT_ALPHA_QID,
    );
    (1.0 - distance).clamp(0.0, 1.0)
}
