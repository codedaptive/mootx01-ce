//! `EstateCoordinator::developer_log_target_for_door`: The developer signal log for `handle` as the
//! request's `door` writes it: the configured path for no door or `memory_search`, the
//! door-prefixed sibling otherwise (`recall_signal_log::door_path`).

use super::*;

impl EstateCoordinator {
    /// The developer signal log for `handle` as the request's `door` writes
    /// it: the configured path for no door or `memory_search`, the
    /// door-prefixed sibling otherwise (`recall_signal_log::door_path`).
    pub(crate) fn developer_log_target_for_door(
        &self, handle: &EstateHandle, door: Option<&str>,
    ) -> Option<(String, Option<String>)> {
        #[cfg(feature = "developer")]
        {
            self.developer_log_target(handle)
                .map(|(path, run_id)| (crate::recall_signal_log::door_path(&path, door), run_id))
        }
        #[cfg(not(feature = "developer"))]
        { let _ = (handle, door); None }
    }
}
