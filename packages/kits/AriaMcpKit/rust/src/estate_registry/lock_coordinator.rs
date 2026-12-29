//! `lock_coordinator`: the coordinator lock, poison reported as an error.

use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;

/// Locks the coordinator, reporting a poisoned lock as an error rather than
/// panicking. The open path is reachable from a running server (a mount), and
/// a thread that panicked holding the lock must not take the opener down too.
pub(super) fn lock_coordinator(
    coord: &Arc<std::sync::Mutex<EstateCoordinator>>,
) -> Result<std::sync::MutexGuard<'_, EstateCoordinator>, String> {
    coord
        .lock()
        .map_err(|poisoned| format!("aria-mcp: the estate coordinator lock is poisoned: {poisoned}"))
}
