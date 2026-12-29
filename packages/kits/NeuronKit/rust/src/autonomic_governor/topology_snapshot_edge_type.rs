// autonomic_governor/topology_snapshot_edge_type.rs
//
// The `topology_snapshot_edge_type` function.

/// Map the lattice edge type to its wire name `nmf_bond`; other edge types pass through unchanged.
pub(super) fn topology_snapshot_edge_type(edge_type: &str) -> &str {
    if edge_type == "lattice" { "nmf_bond" } else { edge_type }
}
