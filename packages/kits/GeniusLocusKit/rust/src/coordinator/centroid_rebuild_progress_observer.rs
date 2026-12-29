//! `CentroidRebuildProgressObserver`: A host's observer of container-centroid rebuild progress
//! (`set_centroid_rebuild_progress_observer`).

use super::*;

/// A host's observer of container-centroid rebuild progress
/// (`set_centroid_rebuild_progress_observer`).
pub type CentroidRebuildProgressObserver = Arc<dyn Fn(&CentroidRebuildProgress) + Send + Sync>;
