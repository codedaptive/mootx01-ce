use std::sync::atomic::Ordering;

use super::*;

impl EstateCoordinator {
    pub(crate) fn finish_root_rebuild(&self, handle: &EstateHandle, watch: Option<&Arc<RoomRollupWatch>>, landed: u64)
        -> Result<RootRebuildFinish, GeniusLocusKitError> {
        let estate = self.estate_for(handle)?;
        let failure = |error: &dyn std::fmt::Display| GeniusLocusKitError::UnderlyingEstateFailure { reason: error.to_string() };
        let Some(watch) = watch else {
            estate.set_meta(ROOM_ROLLUP_PENDING_META_KEY, "0").map_err(|e| failure(&e))?;
            return Ok(RootRebuildFinish::Cleared);
        };
        if !self.room_rollup_watches.borrow().get(handle).is_some_and(|current| Arc::ptr_eq(current, watch)) {
            return Ok(RootRebuildFinish::Discarded);
        }
        let pending = watch.pending.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if watch.rollups_landed.load(Ordering::SeqCst) != landed {
            return Ok(RootRebuildFinish::Discarded);
        }
        let finish = if pending.is_none() {
            estate.set_meta(ROOM_ROLLUP_PENDING_META_KEY, "0").map_err(|e| failure(&e))?;
            RootRebuildFinish::Cleared
        } else {
            RootRebuildFinish::NotCleared
        };
        watch.root_rebuild_owed.store(false, Ordering::SeqCst);
        Ok(finish)
    }
}
