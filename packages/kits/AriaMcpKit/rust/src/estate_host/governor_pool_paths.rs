use std::path::PathBuf;

/// The governor's pool locations when a host overrides them.
///
/// Production never sets an override. A test sets one, pointing both paths at
/// a scratch directory, so no host reads or writes the platform pool. The
/// override builds the governor with NeuronKit's `new_for_testing_with_pool`,
/// which takes the paths and the topology sink but not the cadences. So with
/// an override the topology cadence is NeuronKit's default (300 s) and the pool
/// reduce runs on every tick. `MOOTX01_TOPOLOGY_CADENCE_SECONDS` and
/// `MOOTX01_POOL_REDUCE_CADENCE_SECONDS` are read only when no override is set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GovernorPoolPaths {
    /// The directory the pool reducer reads submitted tokens from.
    pub dir: PathBuf,
    /// The writable table artifact the reducer merges into.
    pub table_artifact: PathBuf,
}
