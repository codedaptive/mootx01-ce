//! `ResidencyHint`: whether kits hold computed indexes in heap or load them on demand.

/// Controls whether kits hold computed indexes in heap between queries
/// or load from the durable store on demand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResidencyHint {
    /// Indexes loaded from the durable store on demand; OS page cache manages
    /// RAM residency. Float NN search scans the vectors table on every query.
    DiskBacked,
    /// All indexes cached in heap for minimum query latency. The float-lane
    /// index is built lazily on first query per model and evicted on demand,
    /// falling back to the table scan. Default for all production estates.
    #[default]
    RamResident,
}
