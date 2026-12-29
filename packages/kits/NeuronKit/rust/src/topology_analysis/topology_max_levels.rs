// topology_analysis/topology_max_levels.rs
//
// The `TOPOLOGY_MAX_LEVELS` constant.

/// Maximum phase-2 aggregation levels for full Louvain. Typical convergence
/// is 2-4 levels; 10 is generous headroom that still bounds the worst case.
pub const TOPOLOGY_MAX_LEVELS: usize = 10;
