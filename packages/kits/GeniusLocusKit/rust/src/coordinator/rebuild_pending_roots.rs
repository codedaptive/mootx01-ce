use std::sync::atomic::Ordering;

use super::*;

impl EstateCoordinator {
    pub fn rebuild_pending_roots(&self, handle: &EstateHandle, now_millis: i64) -> Result<bool, GeniusLocusKitError> {
        let estate = self.estate_for(handle)?;
        let failure = |error: &dyn std::fmt::Display| GeniusLocusKitError::UnderlyingEstateFailure { reason: error.to_string() };
        let watch = self.room_rollup_watches.borrow().get(handle).cloned();
        if !root_rebuild_meta_pending(estate).map_err(|e| failure(&e))? {
            return Ok(false);
        }
        let landed = watch.as_ref().map_or(0, |watch| watch.rollups_landed.load(Ordering::SeqCst));
        estate.recompute_all_merkle_roots(now_millis).map_err(|e| failure(&e))?;
        Ok(self.finish_root_rebuild(handle, watch.as_ref(), landed)? == RootRebuildFinish::Cleared)
    }
}
