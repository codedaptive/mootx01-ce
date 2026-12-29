// graph_centrality/centrality_graph.rs
//
// The `CentralityGraph` struct.

/// The (node_ids, edges) pair the `neuron_kit::keystones` oracle consumes.
pub struct CentralityGraph {
    /// Live drawer IDs, sorted ascending (stable index space — keystones
    /// returns scores[i] for node_ids[i]).
    pub node_ids: Vec<String>,
    /// Undirected, unit-weight drawer-id edge pairs. keystones drops self-loops
    /// and absent-endpoint edges; we pre-filter to live nodes so the diagnostic
    /// counts are honest and the edge multiset stays identical across ports.
    pub edges: Vec<(String, String)>,
}
