//! `EstateCoordinator::write_recall_trace_batch`: Write one claimed batch of recall-trace jobs:
//! one transaction for the batch, one per job when the batch fails.

use super::*;

type TraceQueue = queuekit::QueueKit<Box<dyn queuekit::QueueBackend>>;
type DecodedJob = (queuekit::JobId, queuekit::SessionId, RecallTraceJob);

impl EstateCoordinator {
    /// Write one claimed batch of `recall-trace` jobs into `recall_trace`.
    ///
    /// A payload that does not decode is replied Blocked and logged: it never
    /// decodes on a later claim either. The decoded jobs' rows go in one
    /// `insert_recall_traces_at` call (one transaction), stamped with the
    /// latest `recalled_at_millis` in the batch; on success each job is replied
    /// Done. When the batch fails, each job is written alone at its own
    /// `recalled_at_millis`, so only the jobs that fail stay queued. A job that
    /// fails alone and whose row ids are all in `recall_trace` already (its
    /// commit landed and the ack did not) counts as written and is replied
    /// Done. Any other failing job is logged, counted in `jobs_held` and pushed
    /// to `unsettled`, which the caller releases when the pass ends.
    pub(super) fn write_recall_trace_batch(
        &self,
        queue: &TraceQueue,
        estate: &Estate,
        claimed: Vec<(queuekit::Job, queuekit::SessionId)>,
        report: &mut RecallTraceWriteReport,
        unsettled: &mut Vec<(queuekit::JobId, queuekit::SessionId)>,
    ) {
        let mut jobs: Vec<DecodedJob> = Vec::with_capacity(claimed.len());
        for (job, session) in claimed {
            match serde_json::from_slice::<RecallTraceJob>(&job.payload) {
                Ok(trace) => jobs.push((job.id, session, trace)),
                Err(e) => {
                    eprintln!("RecallTraceWriter: job {} payload did not decode, replied Blocked: {e}", job.id.0);
                    reply(queue, &job.id, queuekit::ObservationStatus::Blocked);
                }
            }
        }
        let traces: Vec<&RecallTraceJob> = jobs.iter().map(|(_, _, trace)| trace).collect();
        let Some(now) = traces.iter().map(|trace| trace.recalled_at_millis).max() else { return };
        report.transactions += 1;
        match self.insert_queued_recall_traces(estate, &traces, now) {
            Ok(()) => self.settle_committed(queue, &jobs, report, unsettled),
            Err(e) => {
                eprintln!("RecallTraceWriter: batch of {} job(s) failed, writing each alone: {e}", jobs.len());
                for job in &jobs {
                    self.write_one_recall_trace_job(queue, estate, job, report, unsettled);
                }
            }
        }
    }

    /// One job in its own transaction, then the already-written check.
    fn write_one_recall_trace_job(
        &self,
        queue: &TraceQueue,
        estate: &Estate,
        job: &DecodedJob,
        report: &mut RecallTraceWriteReport,
        unsettled: &mut Vec<(queuekit::JobId, queuekit::SessionId)>,
    ) {
        let (job_id, session, trace) = job;
        report.transactions += 1;
        let Err(e) = self.insert_queued_recall_traces(estate, &[trace], trace.recalled_at_millis) else {
            return self.settle_committed(queue, std::slice::from_ref(job), report, unsettled);
        };
        if rows_already_written(estate, trace) {
            count_written(report, trace);
            reply(queue, job_id, queuekit::ObservationStatus::Done);
            return;
        }
        eprintln!("RecallTraceWriter: job {} stays queued: {e}", job_id.0);
        report.jobs_held += 1;
        unsettled.push((job_id.clone(), session.clone()));
    }

    fn insert_queued_recall_traces(&self, estate: &Estate, traces: &[&RecallTraceJob], now: i64) -> Result<(), String> {
        #[cfg(any(test, feature = "test-seams"))]
        if let Some((message, at)) = self.test_force_recall_trace_insert_error.borrow().clone() {
            if at.is_none_or(|at| traces.iter().any(|trace| trace.recalled_at_millis == at)) {
                return Err(message);
            }
        }
        let items: Vec<RecallTraceItem> = traces.iter().flat_map(|trace| trace.items()).collect();
        estate.insert_recall_traces_at(&items, now).map_err(|e| e.to_string())
    }

    /// Count committed jobs written and reply Done to each; under the
    /// single-use ack-loss seam, leave them for the caller's release instead.
    fn settle_committed(
        &self,
        queue: &TraceQueue,
        jobs: &[DecodedJob],
        report: &mut RecallTraceWriteReport,
        unsettled: &mut Vec<(queuekit::JobId, queuekit::SessionId)>,
    ) {
        #[cfg(any(test, feature = "test-seams"))]
        let ack_lost = self.test_force_recall_trace_ack_loss.replace(false);
        #[cfg(not(any(test, feature = "test-seams")))]
        let ack_lost = false;
        for (job_id, session, trace) in jobs {
            count_written(report, trace);
            if ack_lost {
                unsettled.push((job_id.clone(), session.clone()));
            } else {
                reply(queue, job_id, queuekit::ObservationStatus::Done);
            }
        }
    }
}

fn count_written(report: &mut RecallTraceWriteReport, trace: &RecallTraceJob) {
    report.jobs_written += 1;
    report.rows_written += trace.rows.len();
}

/// Whether every row id of `trace` is in `recall_trace`, read through LocusKit's
/// window read at the job's instant (both bounds inclusive): LocusKit's
/// `Estate` has no by-id trace read.
fn rows_already_written(estate: &Estate, trace: &RecallTraceJob) -> bool {
    let at = persistence_kit::timestamp::format_iso8601(trace.recalled_at_millis);
    match estate.recent_recall_traces(&at, &at) {
        Ok(rows) => {
            let present: HashSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
            trace.rows.iter().all(|row| present.contains(row.id.as_str()))
        }
        Err(e) => {
            eprintln!("RecallTraceWriter: already-written check failed: {e:?}");
            false
        }
    }
}

fn reply(queue: &TraceQueue, job_id: &queuekit::JobId, status: queuekit::ObservationStatus) {
    if let Err(e) = queue.reply(job_id, status, vec![]) {
        eprintln!("RecallTraceWriter: reply to job {} failed: {e:?}", job_id.0);
    }
}
