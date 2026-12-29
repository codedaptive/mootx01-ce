//! `EstateCoordinator::write_recall_trace_jobs`: The recall-trace writer's core loop, shared by
//! the background writer and the readers' drain.

use super::*;
use crate::brain::foreground_gate::ForegroundGate;

/// Recall jobs claimed per insert transaction (designer ruling #88291: 8 recalls
/// per transaction): small enough that one transaction holds the estate's
/// transaction gate briefly, large enough that 9 queued recalls take 2.
const JOBS_PER_TRANSACTION: usize = 8;

impl EstateCoordinator {
    /// Move the jobs queued on the `recall-trace` stream into `recall_trace`.
    ///
    /// Loop: read `gate` (when given) and stop with `gave_way` while it is
    /// held; claim up to 8 jobs; none left → stop; write them as one batch
    /// (`write_recall_trace_batch`). A job that cannot be written stays claimed
    /// until the pass ends and is released then, so each job is tried at most
    /// once per pass and an unwritable job never spins the loop; the jobs
    /// behind it are still written.
    ///
    /// Mounts the queue first, so jobs a previous process left in
    /// `queue.sqlite` are written after a reopen. A frozen or stale handle
    /// does nothing. `now_epoch_secs` is the caller's clock, which QueueKit
    /// reads only to throttle drain telemetry.
    pub(crate) fn write_recall_trace_jobs(
        &self,
        handle: &EstateHandle,
        gate: Option<&ForegroundGate>,
        now_epoch_secs: f64,
    ) -> RecallTraceWriteReport {
        let mut report = RecallTraceWriteReport::default();
        let Ok(estate) = self.estate_for_verb(handle) else { return report };
        if self.is_frozen_handle(handle) {
            return report;
        }
        self.ensure_dreaming_queue(handle);
        let map = self.dreaming_queues.borrow();
        let Some((queue, _)) = map.get(handle) else { return report };
        let stream = queuekit::StreamId(RecallTraceJob::STREAM_ID.to_string());
        let mut unsettled = Vec::new();
        loop {
            if gate.is_some_and(ForegroundGate::is_busy) {
                report.gave_way = true;
                break;
            }
            let claimed = match queue.drain_for_stream(&stream, JOBS_PER_TRANSACTION, now_epoch_secs) {
                Ok(claimed) if !claimed.is_empty() => claimed,
                Ok(_) => break,
                Err(e) => {
                    eprintln!("RecallTraceWriter: claim failed (estate {:?}): {e:?}", handle.estate_uuid);
                    break;
                }
            };
            self.write_recall_trace_batch(queue, estate, claimed, &mut report, &mut unsettled);
        }
        for (job_id, session) in unsettled {
            if let Err(e) = queue.release(&job_id, &session) {
                eprintln!("RecallTraceWriter: release of job {} failed (estate {:?}): {e:?}", job_id.0, handle.estate_uuid);
            }
        }
        report
    }
}
