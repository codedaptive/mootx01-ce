//! `CentroidRebuildProgress`: One progress report from a full container-centroid rebuild
//! (`rebuild_all_container_centroid_lanes`): sources folded of the estate's total.

/// One progress report from a full container-centroid rebuild
/// (`rebuild_all_container_centroid_lanes`): sources folded of the estate's total. Reported every
/// 10,000 sources and once at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CentroidRebuildProgress {
    pub done: usize,
    pub total: usize,
}
