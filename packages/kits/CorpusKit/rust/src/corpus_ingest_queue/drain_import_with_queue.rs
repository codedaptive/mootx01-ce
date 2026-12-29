// drain_import_with_queue.rs: `Corpus::drain_import_with_queue`, the bulk-import drain body.

use super::*;

impl Corpus {
    /// The IMPORT drain body — the discrete bulk-import twin of
    /// `drain_with_queue`. Claims only `"import"` jobs and ingests them via
    /// `ingest_batch_import` (chunk + BM25 + counts — no bootstrap train, no
    /// embed, so no deferred-vector-index window and no publish). The import
    /// cycle's tail (`Corpus::reindex`) trains the basis once on the full corpus
    /// and embeds every chunk once. No `on_encoded` callback either: per-batch
    /// room rollups are exactly the O(N²) the import path defers to the one
    /// `rollup_after_reindex` pass.
    pub(super) fn drain_import_with_queue(&self, queue: &IngestQueue) -> CorpusKitResult<usize> {
        let claimed = queue
            .drain_for_stream(
                &import_stream_id(),
                INGEST_DRAIN_CLAIM_LIMIT,
                drain_telemetry_now(),
            )
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("import drain: {e:?}")))?;
        if claimed.is_empty() {
            return Ok(0);
        }
        let batch_session = claimed[0].1.clone();
        let batch: Vec<Job> = claimed.into_iter().map(|(job, _session)| job).collect();

        // Decode the batch; undecodable → Blocked, empty-text → Done, rest ingest.
        let mut items: Vec<(String, String, i64)> = Vec::with_capacity(batch.len());
        let mut item_jobs: Vec<&Job> = Vec::with_capacity(batch.len());
        for job in &batch {
            match IngestJob::from_job(job) {
                Err(_) => {
                    let _ = queue.reply(&job.id, ObservationStatus::Blocked, vec![]);
                }
                Ok(ij) if ij.text.is_empty() => {
                    let _ = queue.reply(&job.id, ObservationStatus::Done, vec![]);
                }
                Ok(ij) => {
                    let captured = ij.captured_at_millis();
                    items.push((ij.text, ij.source_id, captured));
                    item_jobs.push(job);
                }
            }
        }
        if !items.is_empty() {
            match self.ingest_batch_import(&items) {
                Ok(()) => {
                    // Same session-fast-path/per-job-fallback completion contract
                    // as the encode drain.
                    let completed = queue
                        .reply_session(&batch_session, ObservationStatus::Done)
                        .unwrap_or(0);
                    if completed == 0 {
                        let completions: Vec<(JobId, ObservationStatus)> = item_jobs
                            .iter()
                            .map(|j| (j.id.clone(), ObservationStatus::Done))
                            .collect();
                        let _ = queue.reply_batch(&completions);
                    }
                }
                Err(e) => {
                    // Batch failed — per-job at-least-once fallback (idempotent:
                    // content-addressed chunk ids make re-ingest harmless). A permanent
                    // refusal reaches each job's own attempt, which replies Blocked once and
                    // records it without retrying.
                    eprintln!(
                        "CorpusKit: ingest_batch_import failed: {e:?} — falling back to per-job import ingest"
                    );
                    for job in &item_jobs {
                        self.ingest_one_import_and_reply(queue, job);
                    }
                }
            }
        }
        Ok(batch.len())
    }
}
