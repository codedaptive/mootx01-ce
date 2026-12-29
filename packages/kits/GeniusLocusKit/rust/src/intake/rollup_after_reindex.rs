use super::verb_fail::verb_fail;
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    /// The deferred Merkle full-tree rollup that follows a reindex.
    /// Batch capture skips per-drawer rollup to avoid O(N²) work; this O(N)
    /// full-tree pass runs once and is idempotent on an already-current tree.
    /// Its callers: `finish_missing_drawers` for an unscoped plan (`among`
    /// absent), and AriaMcpKit's `run_reindex_missing_drawers`, which
    /// re-acquires the coordinator lock briefly for it after the lock-free
    /// enqueue.
    pub fn rollup_after_reindex(
        &self,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<(), VerbDispatchError> {
        let estate = self
            .estate_for(handle)
            .map_err(|_| VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid })?;
        estate
            .rollup_all_merkle_roots(now)
            .map_err(|e| verb_fail("rollupAfterReindex", format!("rollup_after_reindex: rollup_all_merkle_roots failed: {e}")))?;
        Ok(())
    }
}
