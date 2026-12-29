//! `EstateCoordinator::write_queued_recall_traces`: The background recall-trace writer's pass,
//! under Calm scheduling's back-off.

use super::*;
use crate::brain::calm_schedule::backoff_wait_millis;

impl EstateCoordinator {
    /// One background pass of the recall-trace writer: moves queued trace jobs
    /// into `recall_trace` in transactions of at most 8 jobs, reading the
    /// foreground gate before each and giving way while it is held.
    ///
    /// Back-off (GENIUSLOCUSKIT_SPEC Calm scheduling), per handle in
    /// `recall_trace_write_calm` as (passes, next attempt in epoch ms):
    /// - a pass before the next attempt claims nothing and returns `deferred`;
    /// - a pass that gives way leaves the state as it is;
    /// - a pass that writes a job, or leaves nothing queued, returns to base:
    ///   the entry is removed, so a handle at base holds no entry.
    ///
    /// `now_millis` is the caller's clock in epoch milliseconds. Returns
    /// `EstateNotOpen` for a stale handle. A frozen handle writes nothing.
    pub fn write_queued_recall_traces(
        &self,
        handle: &EstateHandle,
        now_millis: i64,
    ) -> Result<RecallTraceWriteReport, VerbDispatchError> {
        self.estate_for_verb(handle)?;
        let calm = self.recall_trace_write_calm.borrow().get(handle).copied();
        if calm.is_some_and(|(_, next_attempt_at)| now_millis < next_attempt_at) {
            return Ok(RecallTraceWriteReport { deferred: true, ..RecallTraceWriteReport::default() });
        }
        let report = self.write_recall_trace_jobs(handle, Some(&self.foreground_gate), now_millis as f64 / 1000.0);
        if report.gave_way {
            return Ok(report);
        }
        if report.jobs_written == 0 && self.pending_recall_trace_jobs(handle) > 0 {
            let passes = calm.map_or(0, |(passes, _)| passes).saturating_add(1);
            let next_attempt_at = now_millis.saturating_add(backoff_wait_millis(passes));
            self.recall_trace_write_calm.borrow_mut().insert(*handle, (passes, next_attempt_at));
        } else {
            self.recall_trace_write_calm.borrow_mut().remove(handle);
        }
        Ok(report)
    }
}
