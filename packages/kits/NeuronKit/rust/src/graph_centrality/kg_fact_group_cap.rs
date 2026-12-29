// graph_centrality/kg_fact_group_cap.rs
//
// The `KG_FACT_GROUP_CAP` constant.

/// Maximum number of drawers per KGFact subject group that receive clique
/// edges in the centrality graph. A generic subject shared by hundreds of
/// drawers would otherwise emit O(n^2) pairs; the cap keeps that bounded.
/// Only the first `KG_FACT_GROUP_CAP` members in ascending id order are
/// bonded. Members beyond the cap stay in `node_ids` but gain no edge from
/// that subject, so they score 0.0 unless a tunnel bonds them (spec C-16).
///
/// Equals Swift `GraphCentralityAdjacency.kgFactGroupCap`
/// (GraphCentralityProducer.swift:60) and the topology lens's
/// `KGFACT_CLIQUE_CAP` (topology_analysis/kgfact_clique_cap.rs:13). The two Rust constants are
/// kept separate because they bound two different adjacency builders, as in
/// Swift, where `kgFactCliqueCap` and `kgFactGroupCap` are also separate.
pub const KG_FACT_GROUP_CAP: usize = 50;
