// drain_content_pass.rs: `CorpusContentEngine::drain_content_pass`, one
// claim-process-reply pass of the encode drain, which hands a busy pass's
// claimed jobs back to pending.
//
// Tests: the content_engine_queue::tests unit test
// busy_store_leaves_the_job_pending_and_never_blocks_it.

use super::*;
use queuekit::QueueClaimGate;

impl CorpusContentEngine {
    /// One claim-process-reply pass. A busy store anywhere in the pass hands
    /// every still-claimed job back to the pending frontier (see
    /// `drain_claimed_batch` for the per-job case) and surfaces the busy error
    /// so the worker backs off; no other error releases anything.
    pub(super) fn drain_content_pass(
        &self,
        queue: &ContentQueue,
        terminal_completions: &ContentTerminalCompletions,
        settle_gate: Option<&Arc<dyn QueueClaimGate>>,
    ) -> CorpusKitResult<ContentDrainPass> {
        // Claiming can retire malformed stored rows in the claim transaction.
        // Release this fence before preparation and callbacks run.
        let claimed = match terminal_completions.begin(queue).and_then(|_completion| {
            queue.drain_for_stream(&content_encode_stream_id(), content_drain_claim_limit(), drain_now())
        }) {
            Ok(claimed) => claimed,
            Err(e) => {
                let error = CorpusKitError::StoreUnavailable(format!("content drain: {e:?}"));
                // A busy claim invalidates every earlier tick, as a busy pass does.
                // It claimed nothing, so nothing is released.
                if error.is_store_busy() {
                    self.note_drain_busy_failure();
                }
                return Err(error);
            }
        };
        if claimed.is_empty() {
            return Ok(ContentDrainPass { claimed: 0, deferred_busy: 0, settle_skipped_at: None });
        }
        // Keep the batch session: one session tags the whole single-pass claim,
        // so it brackets this drain unit end-to-end.
        let unit_session_id = claimed
            .first()
            .map(|(_, session)| session.0.clone())
            .unwrap_or_default();
        let batch: Vec<Job> = claimed.into_iter().map(|(job, _session)| job).collect();
        match self.drain_claimed_batch(queue, terminal_completions, &batch, &unit_session_id, settle_gate) {
            Err(error) if error.is_store_busy() => {
                // Preparation and earlier phases may have ticked before a late
                // write failed busy. None of those ticks can re-arm a later wait.
                self.note_drain_busy_failure();
                // The pass could not finish because the store was busy: none of
                // these jobs failed. Jobs the pass already replied are "done"
                // and stay so (release moves only still-claimed rows); the rest
                // return to pending and are re-driven idempotently.
                let ids: Vec<JobId> = batch.iter().map(|job| job.id.clone()).collect();
                if let Err(release_error) = queue.release_jobs(&ids) {
                    eprintln!(
                        "CorpusKit: could not release {} claimed content job(s) after a busy store: {release_error:?}",
                        ids.len()
                    );
                }
                Err(error)
            }
            other => other,
        }
    }
}
