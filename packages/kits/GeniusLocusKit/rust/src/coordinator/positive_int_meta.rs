//! `EstateCoordinator::positive_int_meta`: Fail-quiet positive-integer manifest read: a stale
//! handle, an absent key or a malformed value all yield `None` so a bad provision never breaks an
//! open.

use super::*;

impl EstateCoordinator {
    /// Fail-quiet positive-integer manifest read: a stale handle, an absent
    /// key or a malformed value all yield `None` so a bad provision never
    /// breaks an open.
    pub(super) fn positive_int_meta(&self, handle: &EstateHandle, key: &str) -> Option<usize> {
        let estate = self.estate_for(handle).ok()?;
        let raw = estate.meta(key).ok()??;
        raw.trim().parse::<usize>().ok().filter(|v| *v > 0)
    }
}
