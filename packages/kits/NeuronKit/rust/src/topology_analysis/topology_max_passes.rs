// topology_analysis/topology_max_passes.rs
//
// The `TOPOLOGY_MAX_PASSES` constant.

/// Louvain passes per level for the topology snapshot. Higher than the lens
/// default (10) because the dashboard graph is read far less often than the
/// lens surfaces and benefits from the extra convergence on larger estates.
pub const TOPOLOGY_MAX_PASSES: usize = 20;
