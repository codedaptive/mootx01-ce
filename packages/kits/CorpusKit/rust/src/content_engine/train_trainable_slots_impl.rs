// One function of 388 lines; it stays whole under the small-files conversion's no-logic-change rule.

use super::*;

impl CorpusContentEngine {
    /// The training pass. With `staged` (the reindex pass), both commit sites
    /// write counts, references, subsumed markers and sentinels as usual but
    /// stage each trained basis row in `staged` instead of committing it, so
    /// the reindex publish commits the basis together with its generation;
    /// `staged` also keeps each displaced serving provider for the restore.
    /// The in-memory install and the basis-generation bump happen here either way.
    /// `only_models` (a settle's pass) restricts training to those trainable slots.
    pub(super) fn train_trainable_slots_impl(
        &self,
        now_millis: i64,
        force: bool,
        budget: Option<&RetrainingBudget>,
        bounded_ids: Option<Vec<CorpusContentId>>,
        mut staged: Option<&mut StagedBases>,
        only_models: Option<&[String]>,
    ) -> CorpusKitResult<std::collections::BTreeMap<String, String>> {
        // Publication replaces the base snapshot and deletes only reference
        // deltas represented by that snapshot. Exclude admission while the
        // snapshot is accumulated and published so a post-snapshot reference
        // cannot be deleted as though it had been subsumed.
        let _commit_guard = self
            .counts_commit_lock
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("counts commit lock poisoned".into()))?;
        let indexed_states: BTreeMap<String, CorpusIndexState> = self
            .index_state
            .all_states()?
            .into_iter()
            .filter(|state| state.content_id != FEED_CURSOR_ROW_ID)
            .map(|state| (state.content_id.clone(), state))
            .collect();
        let mut digests = BTreeMap::new();

        // Clear the training-path decisions recorded by an earlier call, so only
        // this call's decisions are held.
        {
            let mut decisions = self.training_path_decisions.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("training_path_decisions mutex poisoned".into())
            })?;
            decisions.clear();
        }

        let all_ids = match bounded_ids { Some(ids) => ids, None => self.source.active_content_ids()? };
        if all_ids.is_empty() {
            return Ok(digests);
        }

        // Build the candidate list: the trainable slots (within `only_models`),
        // with their current digest and fresh-basis blob. The routing below decides for each
        // candidate whether it needs corpus training, counts training, or can
        // be skipped entirely (non-forced, established basis, counts restore;
        // pending references do not prevent the skip).
        struct TrainCandidate {
            slot_index: usize,
            model_id: String,
            model_version: String,
            fresh_basis_blob: Vec<u8>,
            existing_digest: String, // empty = first-ever train
        }
        let mut candidates: Vec<TrainCandidate> = Vec::new();
        for (slot_index, slot) in self.slots.iter().enumerate() {
            let Some(blob) = &slot.fresh_basis_blob else {
                continue;
            };
            if only_models.is_some_and(|only| !only.contains(&slot.model_id)) {
                continue;
            }
            let model_id = slot.model_id.clone();
            let existing_digest = slot
                .basis_digest
                .lock()
                .map_err(|_| {
                    CorpusKitError::StoreUnavailable("basis digest mutex poisoned".into())
                })?
                .clone();
            let model_version = slot
                .handle
                .lock()
                .map_err(|_| {
                    CorpusKitError::StoreUnavailable("provider handle mutex poisoned".into())
                })?
                .provider()
                .model_version()
                .to_string();
            candidates.push(TrainCandidate {
                slot_index,
                model_id,
                model_version,
                fresh_basis_blob: blob.clone(),
                existing_digest,
            });
        }

        // ── Routing: non-force skip / first-train / counts-path ────────────────
        //
        // Routing, in order, forced or not (S-158):
        //   1. a budget is set → corpus path, Corpus(NotCountsCapable).
        //   2. untrained slot (empty existing_digest) or no persisted basis row →
        //      first training. The counts path cannot restore around a basis that
        //      is not there. Records Corpus(FirstTrain).
        //   3. counts restore miss (no counts row under the current key, the
        //      invalidation sentinel, or a stale counts frame) → corpus path,
        //      Corpus(NoCountsRow), recorded here so the corpus-publish fallback
        //      below cannot relabel it.
        //   4. non-force, established slot whose counts restore → SKIP entirely.
        //      The drift gate owns WHEN a retrain happens; non-force callers
        //      (engine open, ingest-path triggers) must NOT opportunistically
        //      retrain trained slots. The decision seam records nothing for
        //      skipped slots (absent = skip semantics).
        //   5. force == true, established slot whose counts restore → attempt the
        //      counts path. Its guard chain (NotCountsCapable, DeltaNotFoldSafe,
        //      PopulationMismatch, PendingUnresolvable) decides. An empty pending
        //      delta folds nothing, publishes, and records CountsRestore.
        //
        // Publication on either path bumps the basis generation to invalidate
        // coverage and trigger the re-embed backfill.
        let mut jobs = Vec::new();
        let mut counts_path_publications = 0;
        for candidate in &candidates {
            let job_proto = ProviderTrainingJob {
                slot_index: candidate.slot_index,
                model_id: candidate.model_id.clone(),
                model_version: candidate.model_version.clone(),
                fresh_basis_blob: candidate.fresh_basis_blob.clone(),
            };

            if budget.is_some() {
                let _ = self.record_path_decision(
                    &candidate.model_id,
                    TrainingPathDecision::Corpus(CorpusPathReason::NotCountsCapable),
                );
                jobs.push(job_proto);
                continue;
            }

            // Untrained slot or no persisted basis row → first training, force
            // or not. The basis presence check is metadata-only (no payload read).
            if candidate.existing_digest.is_empty()
                || self
                    .basis_store
                    .trained_chunk_count(&candidate.model_id, &candidate.model_version)?
                    .is_none()
            {
                let _ = self.record_path_decision(
                    &candidate.model_id,
                    TrainingPathDecision::Corpus(CorpusPathReason::FirstTrain),
                );
                jobs.push(job_proto);
                continue;
            }

            // Established slot whose counts cannot be restored → corpus path,
            // force or not, ahead of the capability probe and the fold-safe
            // guard. Recorded now so the corpus-publish fallback cannot relabel it.
            if self.counts_restore_misses(&job_proto)? {
                let _ = self.record_path_decision(
                    &candidate.model_id,
                    TrainingPathDecision::Corpus(CorpusPathReason::NoCountsRow),
                );
                jobs.push(job_proto);
                continue;
            }

            // Non-force + established slot whose counts restore → skip.
            // The drift gate owns when retraining happens; skip without recording
            // a decision (absent from seam = skip semantics, see seam doc).
            if !force {
                digests.insert(
                    candidate.model_id.clone(),
                    candidate.existing_digest.clone(),
                );
                continue;
            }

            // force == true, established slot whose counts restore → try the
            // counts path. The guard chain decides; an empty pending delta folds
            // nothing, publishes, and records CountsRestore.
            match self.try_counts_path_for_job(
                &job_proto,
                &all_ids,
                indexed_states.len(),
                now_millis,
                staged.as_deref_mut(),
            ) {
                Ok(Some(decision)) => {
                    // Counts path succeeded. Record decision and collect the
                    // new basis digest so it can be returned in `digests`.
                    let new_digest = self.slots[candidate.slot_index]
                        .basis_digest
                        .lock()
                        .map(|g| g.clone())
                        .unwrap_or_default();
                    let _ = self.record_path_decision(&candidate.model_id, decision);
                    digests.insert(candidate.model_id.clone(), new_digest);
                    counts_path_publications += 1;
                    // Do NOT push to jobs — counts path handled it.
                }
                Ok(None) => {
                    // Guard chain rejected; decision already recorded by
                    // try_counts_path_for_job. Fall through to corpus path.
                    jobs.push(job_proto);
                }
                Err(_) => {
                    // Unexpected I/O failure. Fall back to corpus path so the
                    // engine does not stall permanently.
                    jobs.push(job_proto);
                }
            }
        }

        let cap = if budget.is_some() { jobs.len().max(1) }
            else { Self::provider_training_parallelism(all_ids.len(), jobs.len()) };
        for job_batch in jobs.chunks(cap) {
            let attempts: Vec<(PreparedProviderTraining, RetrainingOutcome)> = std::thread::scope(|scope| {
                let handles: Vec<_> = job_batch
                    .iter()
                    .map(|job| {
                        let owned_job = ProviderTrainingJob {
                            slot_index: job.slot_index,
                            model_id: job.model_id.clone(),
                            model_version: job.model_version.clone(),
                            fresh_basis_blob: job.fresh_basis_blob.clone(),
                        };
                        scope.spawn(|| {
                            self.prepare_provider_training(
                                owned_job,
                                &all_ids,
                                &indexed_states,
                                now_millis,
                                budget,
                            )
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|handle| {
                        handle.join().map_err(|_| {
                            CorpusKitError::StoreUnavailable(
                                "provider training worker panicked".into(),
                            )
                        })?
                    })
                    .collect::<CorpusKitResult<Vec<_>>>()
            })?;

            let mut prepared = Vec::with_capacity(attempts.len());
            for (result, outcome) in attempts {
                match outcome {
                    RetrainingOutcome::Completed => prepared.push(result),
                    RetrainingOutcome::Skipped(reason) => {
                        return Err(CorpusKitError::RetrainingSkipped(reason));
                    }
                }
            }

            Self::check_retraining_budget(budget)?;
            for result in prepared {
                let model_id = result.job.model_id.clone();
                {
                    let mut seam = self.train_fault_before_commit_model.lock().unwrap();
                    if seam.as_deref() == Some(model_id.as_str()) {
                        *seam = None;
                        return Err(CorpusKitError::InvalidConfiguration(format!(
                            "injected training fault before commit: {model_id}"
                        )));
                    }
                }

                let commit_basis = staged.is_none();
                let basis_store = &self.basis_store;
                let counts_store = &self.counts_store;
                self.storage
                    .transaction(persistence_kit::IsolationLevel::Serializable, &mut |txn| {
                        let rows = txn.row_store();
                        if commit_basis {
                            basis_store
                                .upsert_into(&result.basis_row, &rows)
                                .map_err(|e| persistence_kit::StorageError::BackendError {
                                    underlying: format!("{e:?}"),
                                })?;
                        }
                        // Routed through persist_counts_into so a provider whose counts scale with
                        // vocabulary is written as term rows rather than one bind.
                        counts_store
                            .persist_counts_into(
                                result.counts_accumulator.as_ref(),
                                &result.counts_row.model_id,
                                &result.counts_row.model_version,
                                result.counts_row.document_count,
                                result.counts_row.vocab_size,
                                result.counts_row.updated_at_millis,
                                &rows,
                                // The training commit is the full-corpus retrain
                                // the migration queues — the one write path
                                // entitled to replace the sentinel.
                                true,
                            )
                            .map_err(|e| persistence_kit::StorageError::BackendError {
                                underlying: format!("{e:?}"),
                            })?;
                        counts_store
                            .delete_references_into(
                                &result.job.model_id,
                                &result.job.model_version,
                                &rows,
                            )
                            .map_err(|e| persistence_kit::StorageError::BackendError {
                                underlying: format!("{e:?}"),
                            })?;
                        for reference in &result.subsumed_references {
                            counts_store
                                .upsert_reference_into(reference, &rows)
                                .map_err(|e| persistence_kit::StorageError::BackendError {
                                    underlying: format!("{e:?}"),
                                })?;
                        }
                        // Write unresolved IDs' non-subsumed sentinels AFTER deletion so
                        // they remain pending outside the trained base. Their metadata
                        // retains the indexed checkpoint, or 0/"" when absent (S-448).
                        for reference in &result.skipped_references {
                            counts_store
                                .upsert_reference_into(reference, &rows)
                                .map_err(|e| persistence_kit::StorageError::BackendError {
                                    underlying: format!("{e:?}"),
                                })?;
                        }
                        Ok(())
                    })
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;

                let slot = &self.slots[result.job.slot_index];
                self.install_trained_basis(
                    result.job.slot_index,
                    result.provider,
                    result.basis_digest.clone(),
                    result.basis_row,
                    staged.as_deref_mut(),
                );
                {
                    let mut counts = slot.counts.lock().unwrap();
                    *counts = Some(crate::corpus::CountsState {
                        accumulator: result.counts_accumulator,
                        document_count: result.counts_row.document_count,
                        vocab_anchor: result.counts_row.vocab_size,
                        growth_term_digests: BTreeSet::new(),
                    });
                }
                digests.insert(model_id.clone(), result.basis_digest);
                // Record a corpus-path decision for this model only if none is
                // set. Routing records NotCountsCapable (budget), FirstTrain or
                // NoCountsRow (restore miss) before pushing a job, and
                // try_counts_path_for_job records its guard reason before
                // returning Ok(None), so none of those is overwritten. A
                // counts-path attempt that returns Err without a recorded
                // decision gets FirstTrain as its default label.
                let _ = self.record_path_decision_if_absent(
                    &model_id,
                    TrainingPathDecision::Corpus(CorpusPathReason::FirstTrain),
                );

                {
                    let mut seam = self.train_fault_after_model.lock().unwrap();
                    if seam.as_deref() == Some(model_id.as_str()) {
                        *seam = None;
                        return Err(CorpusKitError::InvalidConfiguration(format!(
                            "injected training fault after commit: {model_id}"
                        )));
                    }
                }
            }
        }
        // Bump the global basis-generation counter once when either path
        // published a basis. The counter is 4 bits (0–15); at wraparound (back to 0)
        // all coverage bits and generation stamps are cleared from every
        // content row so the backfill path re-stamps them under the new basis.
        if !jobs.is_empty() || counts_path_publications > 0 {
            let new_gen = self.index_state.increment_basis_generation()?;
            if new_gen == 0 {
                // Generation wrapped: sweep all rows and clear their coverage
                // bits so the backfill path re-covers them under generation 0.
                self.index_state.reset_generation_sweep()?;
            }
            self.current_basis_generation
                .store(new_gen, Ordering::Release);
        }
        Ok(digests)
    }
}
