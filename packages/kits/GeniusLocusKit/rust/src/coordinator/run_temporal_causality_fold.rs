//! `EstateCoordinator::run_temporal_causality_fold`: Standing signals enqueue/coalesce; they never
//! wait for the full fold.

use super::*;

impl EstateCoordinator {
    /// Standing signals enqueue/coalesce; they never wait for the full fold.
    pub fn run_temporal_causality_fold(
        &mut self, handle: &EstateHandle, now_millis: i64,
    ) -> Result<(), VerbDispatchError> {
        self.request_matrix_refresh_for_verb("runTemporalCausalityFold", handle, now_millis, Default::default(), false).map(|_| ())
    }
}
