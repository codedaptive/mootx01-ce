//! `RebuildProgressObserver`: A host's rebuild progress observer (`set_rebuild_progress_observer`):
//! called on the retraining thread once per report.

use super::*;

/// A host's rebuild progress observer (`set_rebuild_progress_observer`):
/// called on the retraining thread once per report.
pub type RebuildProgressObserver = Arc<dyn Fn(&RebuildProgress) + Send + Sync>;
