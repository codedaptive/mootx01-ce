use std::collections::HashSet;

use super::missing_drawer_plan::MissingDrawerPlan;
use super::reindex_passes::reindex_passes;
use super::verb_fail::verb_fail;
use crate::coordinator::{EstateCoordinator, VerbDispatchError};

impl EstateCoordinator {
    /// Queues the plan's next pass on the Corpus's encode queue, skipping
    /// drawers a live encode job already covers or that were indexed since the
    /// sweep, and returns the count of jobs it queued, which may be 0, or
    /// `None` when no pass is left. A plan runs at most 1000 passes.
    ///
    /// # Errors
    ///
    /// `EstateNotOpen` when a pass is left and the estate was closed, or closed
    /// and reopened, since the plan was made; the pass is not queued. A failed
    /// live-job read, index read or enqueue returns `VerbDispatchError::Verb`.
    pub fn enqueue_missing_pass(
        &self,
        plan: &mut MissingDrawerPlan,
    ) -> Result<Option<usize>, VerbDispatchError> {
        let Some(slice) = reindex_passes(&plan.jobs, plan.per_pass).nth(plan.next_pass) else {
            return Ok(None);
        };
        plan.ensure_open(self)?;
        let live = plan.corpus.live_encode_content_ids().map_err(|e| {
            verb_fail("enqueueMissingDrawers", format!("enqueue_missing_drawers: live_encode_content_ids failed: {e}"))
        })?;
        let candidates: HashSet<String> = slice
            .iter()
            .filter(|(job, _)| !live.contains(&job.content_id))
            .map(|(job, _)| job.content_id.clone())
            .collect();
        let indexed = if candidates.is_empty() {
            HashSet::new()
        } else {
            plan.corpus.indexed_source_ids_among(&candidates).map_err(|e| {
                verb_fail("enqueueMissingDrawers", format!("enqueue_missing_drawers: indexed_source_ids_among failed: {e}"))
            })?
        };
        let kept: Vec<_> = slice
            .iter()
            .filter(|(job, _)| {
                candidates.contains(&job.content_id) && !indexed.contains(&job.content_id)
            })
            .cloned()
            .collect();
        if !kept.is_empty() {
            plan.corpus.enqueue_change_batch(&kept).map_err(|e| {
                verb_fail("enqueueMissingDrawers", format!("enqueue_missing_drawers: enqueue_change_batch failed: {e}"))
            })?;
        }
        let queued = kept.len();
        plan.next_pass += 1;
        plan.total += queued;
        Ok(Some(queued))
    }
}
