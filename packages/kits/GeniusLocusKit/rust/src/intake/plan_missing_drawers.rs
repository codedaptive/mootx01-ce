use std::collections::HashSet;

use super::missing_drawer_plan::MissingDrawerPlan;
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    /// Sweeps the drawers `among` names (every active drawer when `None`) for
    /// ones the Corpus has not indexed and returns them as a plan of passes of
    /// at most `reindex_max_jobs()` jobs, the limit read now.
    ///
    /// # Errors
    ///
    /// A handle not in the registry returns `EstateNotOpen`. No Corpus, or
    /// nothing missing, returns `Ok(None)`.
    pub fn plan_missing_drawers(
        &self,
        handle: &EstateHandle,
        among: Option<&HashSet<String>>,
        write_instant_millis: i64,
    ) -> Result<Option<MissingDrawerPlan>, VerbDispatchError> {
        let Some((corpus, jobs, _indexed, _scanned)) =
            self.sweep_reindex_missing(handle, among, write_instant_millis)?
        else {
            return Ok(None);
        };
        if jobs.is_empty() {
            eprintln!("[GLK/enqueue_missing_drawers] nothing to index: no jobs queued, no rollup");
            return Ok(None);
        }
        let among = among.map(|among| {
            let mut ids: Vec<String> = among.iter().cloned().collect();
            ids.sort();
            ids
        });
        Ok(Some(MissingDrawerPlan {
            handle: *handle,
            corpus,
            jobs,
            among,
            per_pass: self.reindex_max_jobs(),
            next_pass: 0,
            total: 0,
            write_instant_millis,
        }))
    }
}
