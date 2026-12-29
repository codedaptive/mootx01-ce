//! `EstateCoordinator::mount_state`: Return the current mount state for `handle`.

use super::*;

impl EstateCoordinator {
    // MARK: - GLK_PROVISION_001: provision / quiesce / drain / destroy

    /// Return the current mount state for `handle`.
    ///
    /// Returns `Some(Mounted)` for a freshly opened or provisioned estate,
    /// `Some(Quiesced)` after `quiesce`, `Some(Draining)` during `drain`,
    /// and `None` for a stale (never-registered or already-closed) handle.
    pub fn mount_state(&self, handle: &EstateHandle) -> Option<EstateMountState> {
        self.mount_states.get(handle).copied()
    }
}
