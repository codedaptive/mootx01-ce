//! `EstateCoordinator::close_derived_rebuild_span`: Close a derived-rebuild span opened by
//! `open_derived_rebuild_span`.

use super::*;

impl EstateCoordinator {
    /// Close a derived-rebuild span opened by `open_derived_rebuild_span`. A
    /// token from an earlier open of the estate is ignored: `close` drops the
    /// depth and the generation, so a background run that outlives a close
    /// (the above-cap JSON import backfill, the `moot_reindex` backfill)
    /// presents a token the estate no longer honours, and after a reopen it
    /// cannot take a count from the span of the new open's run. The depth
    /// saturates at 0, so a token closed twice cannot hide the next open.
    /// Closing the last span drops the estate's progress report.
    pub fn close_derived_rebuild_span(&self, handle: &EstateHandle, token: DerivedRebuildSpanToken) {
        if self.derived_rebuild_generations.borrow().get(handle) != Some(&token.generation) {
            return;
        }
        let mut depth = self.derived_rebuild_depth.borrow_mut();
        let e = depth.entry(*handle).or_insert(0);
        *e = e.saturating_sub(1);
        if *e == 0 {
            depth.remove(handle);
            self.derived_rebuild_progress.borrow_mut().remove(handle);
        }
    }
}
