// query_work.rs: `QueryWork`, the test-only work counted across one query's cursors.

/// Work counted across one query's cursors, for the deterministic cost test.
/// Test seam, `#[cfg(test)]` only.
#[cfg(test)]
#[derive(Debug, Default, Clone, Copy)]
pub(super) struct QueryWork {
    pub(super) block_lookups: usize,
    pub(super) boundary_comparisons: usize,
    pub(super) posting_steps: usize,
}
