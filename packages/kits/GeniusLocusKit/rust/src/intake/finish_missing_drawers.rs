use super::missing_drawer_plan::MissingDrawerPlan;
use super::verb_fail::verb_fail;
use crate::coordinator::{EstateCoordinator, VerbDispatchError};

impl EstateCoordinator {
    /// Rolls up the Merkle roots once after the plan's passes and returns the
    /// count the passes queued. With `among` it rolls up the rooms and wings
    /// those drawers live in and the estate root; without it the whole tree
    /// (`rollup_after_reindex`).
    ///
    /// # Errors
    ///
    /// `EstateNotOpen` when the estate was closed, or closed and reopened,
    /// since the plan was made; nothing is rolled up. A failed rollup
    /// returns `VerbDispatchError::Verb`.
    pub fn finish_missing_drawers(&self, plan: MissingDrawerPlan) -> Result<usize, VerbDispatchError> {
        eprintln!(
            "[GLK/enqueue_missing_drawers] {} drawers queued on the encode stream in {} passes",
            plan.total, plan.next_pass
        );
        plan.ensure_open(self)?;
        match &plan.among {
            Some(ids) => {
                let estate = self
                    .estate_for(&plan.handle)
                    .map_err(|_| VerbDispatchError::EstateNotOpen { estate_uuid: plan.handle.estate_uuid })?;
                estate.rollup_rooms_for_drawers(ids).map_err(|e| {
                    verb_fail("enqueueMissingDrawers", format!("enqueue_missing_drawers: rollup_rooms_for_drawers failed: {e}"))
                })?;
            }
            None => self.rollup_after_reindex(&plan.handle, plan.write_instant_millis)?,
        }
        Ok(plan.total)
    }
}
