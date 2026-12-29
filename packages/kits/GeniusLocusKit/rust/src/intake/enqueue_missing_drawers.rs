use std::collections::HashSet;

use super::missing_drawers_report::MissingDrawersReport;
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    /// Plans the missing drawers (`plan_missing_drawers`), queues every pass
    /// (`enqueue_missing_pass`), rolls up once (`finish_missing_drawers`) and
    /// returns the report: `enqueued` is the jobs the passes queued, which can
    /// be lower than `missing`, the size of the missing set the sweep found.
    /// It never awaits the encode drain, never drains, never retrains and
    /// writes no reindex-complete marker.
    ///
    /// # Errors
    ///
    /// `EstateNotOpen` for a handle not in the registry. No Corpus, or nothing
    /// missing, returns `Ok` with both counts 0 and no rollup. A failed
    /// live-job read, index read, enqueue or rollup returns
    /// `VerbDispatchError::Verb` naming the step. The passes and the rollup
    /// also return `EstateNotOpen` for an estate closed or reopened since the
    /// plan; `&mut self` keeps that from happening during this call, so only a
    /// caller driving the steps itself, or a test's pass-start hook
    /// (`set_reindex_pass_start_hook_for_tests`), can meet it.
    pub fn enqueue_missing_drawers(
        &mut self,
        handle: &EstateHandle,
        among: Option<&HashSet<String>>,
        write_instant_millis: i64,
    ) -> Result<MissingDrawersReport, VerbDispatchError> {
        let Some(mut plan) = self.plan_missing_drawers(handle, among, write_instant_millis)? else {
            return Ok(MissingDrawersReport { enqueued: 0, missing: 0 });
        };
        let missing = plan.jobs.len();
        loop {
            if let Some(hook) = self.reindex_pass_start_hook_for_tests.take() {
                hook(self);
            }
            if self.enqueue_missing_pass(&mut plan)?.is_none() {
                break;
            }
        }
        Ok(MissingDrawersReport { enqueued: self.finish_missing_drawers(plan)?, missing })
    }
}
