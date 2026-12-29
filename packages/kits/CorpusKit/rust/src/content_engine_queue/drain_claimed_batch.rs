// drain_claimed_batch.rs: `CorpusContentEngine::drain_claimed_batch`, processing one claimed batch.
// One function of 304 lines; stays whole under the small-files conversion's no-logic-change rule.

use super::*;
use crate::drain_claim_gate::refuses;
use queuekit::QueueClaimGate;

impl CorpusContentEngine {
    /// Process one claimed batch: index every job, commit the batch-boundary
    /// checkpoints, reply terminal statuses, then return the jobs deferred
    /// for a busy store to the pending frontier.
    pub(super) fn drain_claimed_batch(
        &self,
        queue: &ContentQueue,
        terminal_completions: &ContentTerminalCompletions,
        batch: &[Job],
        unit_session_id: &str,
        settle_gate: Option<&Arc<dyn QueueClaimGate>>,
    ) -> CorpusKitResult<ContentDrainPass> {
        // One resident-index rebuild per burst.
        self.begin_deferred_vector_index()?;

        // Auto-train once per batch, before per-document work, so the batch's documents
        // embed under some basis. Prevents a degenerate rank-1 basis from freezing when
        // the queue drain fires per-document (impatient inline encoding path).
        //
        // The batch instant is DERIVED FROM THE JOBS, never from the wall clock: the MAX
        // of the batch's submission HLC physical times. Each job's work instant is
        // derived from its submission stamp: for a non-negative write instant it
        // equals the write instant while no earlier submission on the estate's
        // queue clock carried a later instant; otherwise it is the later instant (a
        // fresh clock starts at physical 0, so a negative write instant yields
        // physical 0; one opener's writes at 1000 then 999 both stamp physical 1000;
        // interleaved openers can do the same). The queue clock sends the caller
        // instant as given, with no explicit clamp; SPEC I-26. A
        // wall-clock read here would stamp drain-worker training, the batch-boundary
        // commit and the post-drain settle with load-dependent times and break the
        // pass-`now` determinism rule for callers whose clock is pinned. The batch is
        // never empty here (the claim returns early on an empty claim); 0 is the
        // value the empty case would read, and nothing derived is stamped from it.
        // The batch instant stamps training, claims, every coverage write (parked, or a passage
        // record's immediate one via `DrainWrites`), the counts commit and the settle. Each job's
        // checkpoints and clearing take its work instant (SPEC I-26); neither files a vector.
        let batch_now_millis = batch
            .iter()
            .map(|job| job.submitted_at.physical_time)
            .max()
            .unwrap_or(0);
        self.batch_train_if_needed(batch_now_millis)?;
        // Claims describe the batch, not the first or last upsert. Register once
        // even when the latest job is a remove or an idempotent replay, before
        // any coverage write, and carry the set in `parked` so every job writes
        // float rows only for the lane-1 keys it holds.
        let claimed = self.register_desired_claims(batch_now_millis)?;

        // Pre-scan upsert jobs and batch-fetch all source records in one WHERE…IN
        // query instead of N serial source.record calls. Over-fetching (stale or deduped
        // jobs) is harmless: unused entries are ignored.
        let mut seen_pre_ids = std::collections::HashSet::new();
        let upsert_ids: Vec<String> = batch
            .iter()
            .filter_map(|job| {
                let Ok(payload) = serde_json::from_slice::<ContentIndexJob>(&job.payload) else {
                    return None;
                };
                if payload.kind == ContentIndexJobKind::Upsert
                    && seen_pre_ids.insert(payload.content_id.clone())
                {
                    Some(payload.content_id)
                } else {
                    None
                }
            })
            .collect();
        // Convert owned Strings to &str slices for the batch fetch.
        let upsert_id_refs: Vec<&str> = upsert_ids.iter().map(|s| s.as_ref()).collect();
        let source_records = self.source_records_for(&upsert_id_refs)?;

        let mut encoded_ids: Vec<String> = Vec::new();
        let mut completions: Vec<(JobId, ObservationStatus)> = Vec::with_capacity(batch.len());
        let mut counts_updates: Vec<(String, i64, String, String)> = Vec::new();
        let mut checkpoints: Vec<CorpusIndexState> = Vec::new();
        let mut prepared_upserts: HashSet<(String, i64, String)> = HashSet::new();
        // Index writes are parked in `parked` while jobs prepare and written
        // by `flush_drain_writes` in one keyword transaction (plus one vector
        // and one coverage call), so the batch's postings are one durable
        // commit instead of one per record, and that transaction never stays
        // open across `prepare_queue_job`'s own storage writes. A remove job
        // flushes first so it clears what earlier upserts in the batch
        // indexed.
        let mut parked = DrainWrites::for_batch(batch_now_millis, claimed);
        // The idempotence gate reads every upsert's checkpoint: read the whole
        // claimed batch's checkpoints in one batched indexed statement here
        // instead of one query per record inside the loop.
        self.preread_index_states(&mut parked, &upsert_ids)?;
        // Jobs the store was too busy to attempt, returned to pending after
        // the batch's replies. `busy_content` holds their content IDs so a
        // later job for the same content in this batch waits behind them:
        // running a newer job ahead of a deferred older one would let the
        // older one (a remove, say) clear what the newer one just indexed.
        let mut deferred_busy: Vec<JobId> = Vec::new();
        let mut busy_content: HashSet<String> = HashSet::new();
        for job in batch {
            let payload: ContentIndexJob = match serde_json::from_slice(&job.payload) {
                Ok(p) => p,
                Err(_) => {
                    completions.push((job.id.clone(), ObservationStatus::Blocked));
                    self.drain_progress.fetch_add(1, Ordering::Release);
                    continue;
                }
            };
            if busy_content.contains(&payload.content_id) {
                deferred_busy.push(job.id.clone());
                continue;
            }
            // The work instant is derived from the job's submission stamp (its HLC
            // physical time): for a non-negative write instant it equals the
            // write instant while no earlier submission on the estate's queue
            // clock carried a later instant; otherwise it is the later instant (a
            // fresh clock starts at physical 0, so a negative write instant yields
            // physical 0; one opener's writes at 1000 then 999 both stamp physical
            // 1000; interleaved openers can do the same). The queue clock sends the
            // caller instant as given, with no explicit clamp; SPEC I-26.
            // Deterministic; no clock read for this instant. The work instant stamps this
            // job's checkpoints and derived-state clearing. Claims, coverage and counts
            // take the batch instant; vectors take the record's filed date.
            let work_now = job.submitted_at.physical_time;
            let mut replied = false;
            // Set when the store was busy: the job is neither failed nor
            // retried in place (an immediate retry meets the same lock); it
            // goes back to pending and the worker backs off.
            let mut store_busy = false;
            // Set when the job met a permanent refusal: it is not retried, and is
            // replied `Blocked` below with the refusal kept beside the blocked entry.
            let mut refusal: Option<CorpusKitError> = None;
            for _attempt in 0..CONTENT_INGEST_MAX_ATTEMPTS {
                // Test seam: simulated failure for the named ID.
                if let Err(e) = self.fire_ingest_failure_hook(&payload.content_id) {
                    if e.is_store_busy() {
                        store_busy = true;
                        break;
                    }
                    if e.is_permanent_refusal() {
                        refusal = Some(e);
                        break;
                    }
                    eprintln!(
                        "CorpusKit: content index attempt failed for {}: {e:?}",
                        payload.content_id
                    );
                    continue;
                }
                let upsert_key = payload
                    .digest
                    .as_ref()
                    .map(|digest| (payload.content_id.clone(), payload.revision, digest.clone()));
                let content_already_prepared = upsert_key
                    .as_ref()
                    .map(|key| prepared_upserts.contains(key))
                    .unwrap_or(false);
                let prefetched = source_records.get(payload.content_id.as_str()).cloned();
                if payload.kind == ContentIndexJobKind::Remove {
                    let failed = self.flush_drain_writes(&mut parked, batch_now_millis)?;
                    // A flush is progress only behind work this batch completed.
                    self.drain_progress
                        .fetch_add(u64::from(!completions.is_empty()), Ordering::Release);
                    self.withhold_failed_keyword_content(
                        batch, &failed, &mut checkpoints, &mut counts_updates,
                        &mut prepared_upserts, &mut encoded_ids, &mut completions,
                    );
                }
                match self.prepare_queue_job(
                    &payload,
                    work_now,
                    content_already_prepared,
                    prefetched,
                    Some(&mut parked),
                ) {
                    Ok((job_checkpoints, job_counts_update)) => {
                        if payload.kind == ContentIndexJobKind::Upsert {
                            encoded_ids.push(payload.content_id.clone());
                        } else {
                            // Preserve queue order inside the deferred
                            // checkpoint set: a later remove cancels an
                            // earlier prepared upsert for the same content.
                            checkpoints
                                .retain(|checkpoint| checkpoint.content_id != payload.content_id);
                            prepared_upserts
                                .retain(|(content_id, _, _)| content_id != &payload.content_id);
                            counts_updates
                                .retain(|(content_id, _, _, _)| content_id != &payload.content_id);
                        }
                        if let Some(update) = job_counts_update {
                            counts_updates.push(update);
                        }
                        checkpoints.extend(job_checkpoints);
                        if let Some(key) = upsert_key {
                            prepared_upserts.insert(key);
                        }
                        completions.push((job.id.clone(), ObservationStatus::Done));
                        replied = true;
                        break;
                    }
                    Err(CorpusKitError::StaleRevision(_)) => {
                        // Obsolete by design — done, not blocked.
                        completions.push((job.id.clone(), ObservationStatus::Done));
                        replied = true;
                        break;
                    }
                    Err(e) if e.is_store_busy() => {
                        store_busy = true;
                        break;
                    }
                    Err(e) if e.is_permanent_refusal() => {
                        refusal = Some(e);
                        break;
                    }
                    Err(e) => {
                        eprintln!(
                            "CorpusKit: content index attempt failed for {}: {e:?}",
                            payload.content_id
                        );
                    }
                }
            }
            if store_busy {
                busy_content.insert(payload.content_id.clone());
                deferred_busy.push(job.id.clone());
                continue;
            }
            if !replied {
                // Retry budget spent on a non-busy failure, or a permanent
                // refusal that skipped the budget: terminal. The queue forgets
                // the job, so remember the content as owed.
                self.note_blocked_content(&payload.content_id, payload.kind, refusal);
                completions.push((job.id.clone(), ObservationStatus::Blocked));
            }
            // Only work reaching a reply outcome is per-job progress; busy
            // deferrals and same-content holds must not re-arm the wait.
            self.drain_progress.fetch_add(1, Ordering::Release);
        }
        // Batch phases are progress only for a batch that completed work. A
        // pass whose every job was busy-deferred or held behind one commits
        // nothing; ticking its phases would re-arm the wait on every busy
        // retry (SPEC B-31).
        let phase_tick = u64::from(!completions.is_empty());
        self.drain_progress.fetch_add(phase_tick, Ordering::Release);
        let failed = self.flush_drain_writes(&mut parked, batch_now_millis)?;
        self.drain_progress.fetch_add(phase_tick, Ordering::Release);
        self.withhold_failed_keyword_content(
            batch, &failed, &mut checkpoints, &mut counts_updates,
            &mut prepared_upserts, &mut encoded_ids, &mut completions,
        );
        // Batch-boundary last write: maintained counts and the checkpoints
        // proving those folds are committed atomically, never per record (per-record
        // writes would amplify by O(N·vocab)).
        // queue completion so any failure leaves recoverable references.
        if let Err(error) =
            self.commit_queue_batch(&checkpoints, &counts_updates, batch_now_millis)
        {
            return Err(match self.publish_vector_index() {
                Ok(()) => error,
                Err(publication_error) => CorpusKitError::StoreUnavailable(format!(
                    "{error:?}; resident-index publication after queue commit failure: \
                     {publication_error:?}"
                )),
            });
        }
        self.drain_progress.fetch_add(phase_tick, Ordering::Release);
        // Post-encode coordination fires BEFORE the terminal queue reply so
        // the callback's work is covered by drain-completion accounting:
        // await-drain requires a committed empty frontier, and jobs stay
        // in-flight until the reply below commits. GLK wires room rollup AND
        // drain-stage distillation into this callback; this ordering is what makes
        // "a fully drained estate is a fully distilled estate" a real
        // barrier instead of a race. The callback's encode-end instant is read
        // from the drain clock here, once per unit, after the commit above.
        if !encoded_ids.is_empty() {
            self.fire_on_encoded(&encoded_ids, unit_session_id);
        }
        self.drain_progress.fetch_add(phase_tick, Ordering::Release);
        let settle_skipped_at = if refuses(settle_gate) {
            Some(batch_now_millis)
        } else {
            self.settle_young_basis_if_grown(batch_now_millis, false)?;
            None
        };
        self.drain_progress.fetch_add(phase_tick, Ordering::Release);
        // Each reply remains active until its transaction commits, rolls back,
        // or unwinds; earlier committed replies remain observable as progress.
        if let Err(error) = terminal_completions.reply_committed(queue, &completions) {
            let error = CorpusKitError::StoreUnavailable(format!("content reply batch: {error:?}"));
            return Err(match self.publish_vector_index() {
                Ok(()) => error,
                Err(publication_error) => CorpusKitError::StoreUnavailable(format!(
                    "{error:?}; resident-index publication after queue completion failure: \
                     {publication_error:?}"
                )),
            });
        }
        // Hand the busy-deferred jobs back only now, after the batch's own
        // replies landed: a failure above leaves them claimed like the rest
        // of the batch, and the busy-aware caller releases the whole batch.
        if !deferred_busy.is_empty() {
            queue.release_jobs(&deferred_busy).map_err(|e| {
                CorpusKitError::StoreUnavailable(format!("content release batch: {e:?}"))
            })?;
        }
        Ok(ContentDrainPass {
            claimed: batch.len(),
            deferred_busy: deferred_busy.len(),
            settle_skipped_at,
        })
    }
}
