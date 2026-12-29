use super::*;
use crate::core::resident_marker::ResidentMarker;

/// Probe with the installed hook, or the real resident liveness check.
pub(in crate::commands::db) fn live_resident(pid_file: &Path) -> Option<ResidentMarker> {
    LIVE_RESIDENT.with(|slot| match slot.borrow_mut().as_mut() {
        Some(hook) => hook(pid_file),
        None => super::super::super::serve::live_resident(pid_file),
    })
}
