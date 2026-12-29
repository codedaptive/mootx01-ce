#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DrainLeaseTraceSnapshot {
    pub standby_polls: u64,
    pub holding_entries: u64,
    pub reclaim_runs: u64,
    pub reclaimed_jobs: u64,
}
