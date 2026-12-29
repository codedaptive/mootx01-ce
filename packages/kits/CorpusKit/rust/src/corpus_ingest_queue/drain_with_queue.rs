use super::*;

impl Corpus {
    /// Uses the stream-scoped `drain_for_stream` so it claims only `"encode"`
    /// jobs; jobs of any other stream on the same queue.sqlite are never claimed.
    pub(super) fn drain_with_queue(&self, queue: &IngestQueue) -> CorpusKitResult<usize> {
        let claimed = queue
            .drain_for_stream(
                &encode_stream_id(),
                INGEST_DRAIN_CLAIM_LIMIT,
                drain_telemetry_now(),
            )
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("ingest drain: {e:?}")))?;
        if claimed.is_empty() {
            return Ok(0);
        }
        // Single-pass claim tags the whole batch with ONE session; capture it so
        // the fast path can retire the whole batch in one complete_session call.
        let batch_session = claimed[0].1.clone();
        let batch: Vec<Job> = claimed.into_iter().map(|(job, _session)| job).collect();

        // Enter deferred-index mode for this burst (idempotent across passes): the
        // batch's vector writes append to the resident array but defer the index
        // rebuild to publish_vector_index(), called once when the burst drains to
        // empty (the loop) or at the await_ingest_drain barrier — O(N), not O(N²).
        self.begin_deferred_vector_index()?;

        let mut replies: Vec<(&Job, ObservationStatus)> = Vec::with_capacity(batch.len());
        let mut completed_jobs: Vec<&Job> = Vec::new();
        if !self.ingest_failure_active() {
            // Parallel fast path: collect terminal statuses while decoding and
            // ingesting; no job is replied before the coordination callback.
            let mut items: Vec<(String, String, i64)> = Vec::with_capacity(batch.len());
            let mut item_jobs: Vec<&Job> = Vec::with_capacity(batch.len());
            let mut empty_jobs: Vec<&Job> = Vec::new();
            for job in &batch {
                match IngestJob::from_job(job) {
                    Err(_) => replies.push((job, ObservationStatus::Blocked)),
                    Ok(ij) if ij.text.is_empty() => empty_jobs.push(job),
                    Ok(ij) => {
                        // Compute the capture instant before moving the String
                        // fields out of `ij` (avoids a partial-move borrow).
                        let captured = ij.captured_at_millis();
                        items.push((ij.text, ij.source_id, captured));
                        item_jobs.push(job);
                    }
                }
            }
            // Block undecodable jobs before completing empty jobs or the session.
            replies.extend(empty_jobs.into_iter().map(|job| (job, ObservationStatus::Done)));
            if !items.is_empty() {
                match self.ingest_batch(&items) {
                    Ok(()) => completed_jobs = item_jobs,
                    Err(e) => {
                        // Batch failed — fall back to the per-job path so the
                        // idempotent AT-LEAST-ONCE retry still lands each item. A permanent
                        // refusal is recorded on its own attempt without retrying;
                        // its Blocked reply waits for the coordination callback.
                        eprintln!(
                            "CorpusKit: ingest_batch failed: {e:?} — falling back to per-job ingest"
                        );
                        for job in item_jobs {
                            replies.push((job, self.ingest_one(job)));
                        }
                    }
                }
            }
        } else {
            // Serial path: collect each job's status with test failure-injection active.
            for job in &batch {
                replies.push((job, self.ingest_one(job)));
            }
        }

        // Invoke the installed callback before replies so the drain barrier covers
        // it. CorpusKit never reaches into LocusKit itself. The encode-end instant
        // is read from the drain clock only when the callback fires.
        if let Ok(guard) = self.on_encoded.lock() {
            if let Some(cb) = guard.as_ref() {
                let source_ids: Vec<String> = batch
                    .iter()
                    .filter_map(|j| IngestJob::from_job(j).ok().map(|ij| ij.source_id))
                    .collect();
                if !source_ids.is_empty() {
                    cb(&source_ids, epoch_millis((self.drain_clock)()));
                }
            }
        }
        for (job, status) in replies {
            let _ = queue.reply(&job.id, status, vec![]);
        }
        if !completed_jobs.is_empty() {
            // Complete the successfully ingested batch in one session update.
            // Individual replies for undecodable and empty jobs are attempted
            // before the session-wide Done.
            // A zero count or an error falls back to the explicit ingested job list.
            let completed = queue
                .reply_session(&batch_session, ObservationStatus::Done)
                .unwrap_or(0);
            if completed == 0 {
                let completions: Vec<(JobId, ObservationStatus)> = completed_jobs
                    .iter()
                    .map(|j| (j.id.clone(), ObservationStatus::Done))
                    .collect();
                let _ = queue.reply_batch(&completions);
            }
        }
        Ok(batch.len())
    }
}
