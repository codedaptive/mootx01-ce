//! `close_after_failed_open`: closes an estate whose open failed past admission.

use std::sync::Arc;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

/// Closes `handle` after an open failed past admission, so a failed open leaves
/// no half-wired estate in the shared coordinator. The close result is dropped:
/// the caller is already returning the open's own error, which is the one the
/// operator needs.
pub(super) fn close_after_failed_open(coord: &Arc<std::sync::Mutex<EstateCoordinator>>, handle: &EstateHandle) {
    if let Ok(mut coordinator) = coord.lock() {
        let _ = coordinator.close(handle);
    }
}
