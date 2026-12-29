//! `EstateCoordinator::developer_log_target`: The developer signal log for `handle`: the configured
//! path and run id in a developer build (feature `developer`, recall_signal_log.rs), `None` when
//! none is configured and always `None` in a shipping build, where nothing can configure one.

use super::*;

impl EstateCoordinator {
    /// The developer signal log for `handle`: the configured path and run
    /// id in a developer build (feature `developer`, recall_signal_log.rs),
    /// `None` when none is configured and always `None` in a shipping build,
    /// where nothing can configure one.
    pub(crate) fn developer_log_target(&self, handle: &EstateHandle) -> Option<(String, Option<String>)> {
        #[cfg(feature = "developer")]
        { self.signal_logs.borrow().get(handle).cloned() }
        #[cfg(not(feature = "developer"))]
        { let _ = handle; None }
    }
}
