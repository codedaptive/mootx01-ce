//! `EstateCoordinator::subject_producer_pipeline`: The registered producer's pipeline version, or
//! None while the lane is dark.

use super::*;

impl EstateCoordinator {
    /// The registered producer's pipeline version, or None while the
    /// lane is dark.
    pub fn subject_producer_pipeline(&self, handle: &EstateHandle) -> Option<String> {
        self.subject_producers
            .get(handle)
            .map(|p| p.pipeline_version().to_string())
    }
}
