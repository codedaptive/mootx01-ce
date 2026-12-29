//! `ExpectedScan`: the telemetry one wing's first-tick scan must emit.

/// The telemetry one wing's scan must emit, read off the recipes' own results.
/// `node_count` is the size of the graph the recipes built, which the scan's rows
/// carry as their `node_count` tag. `community_count` is the number of communities
/// Constellation found, which the `community.assignment` row carries as its
/// `community_count` tag and as its value.
pub(super) struct ExpectedScan {
    pub(super) node_count: usize,
    pub(super) community_count: usize,
}
