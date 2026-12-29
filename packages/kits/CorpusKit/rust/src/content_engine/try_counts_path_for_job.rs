// One function of 312 lines; it stays whole under the small-files conversion's no-logic-change rule.

use super::*;

impl CorpusContentEngine {
    /// Attempt the counts path for one provider job. Returns:
    ///   `Ok(Some(decision))` — counts path succeeded; caller does not add the
    ///                          job to `jobs` or pass it to `prepare_provider_training`.
    ///   `Ok(None)`           — counts path not eligible; guard-rejection reason
    ///                          already recorded in `training_path_decisions`.
    ///   `Err(_)`             — unexpected I/O failure; caller falls back to corpus path.
    ///
    /// ## Guard order (attached engine)
    /// The routing in `train_trainable_slots_impl` runs the first guards before
    /// calling here: a set budget → `NotCountsCapable`; an untrained slot or an
    /// absent basis row → `FirstTrain`; a counts restore miss (no counts row,
    /// the invalidation sentinel, or a stale counts frame; `restore_misses`) →
    /// `NoCountsRow`. Only an established slot whose counts restore reaches
    /// this function. Here, in order:
    /// 1. Basis row must still exist (`basis_store.load` returns `Some`) → else
    ///    `FirstTrain` (the row was removed after routing read it)
    /// 2. Fresh-probe `finalize_from_counts()` must return `true` → else `NotCountsCapable`
    /// 3. With pending references, `counts_delta_fold_safe()` must return `true`
    ///    → else `DeltaNotFoldSafe`; an empty pending set passes this guard
    /// 4. Population: `basisRow.trainedChunkCount + pendingRefs.len() == allIDs.len()`
    ///    → else `PopulationMismatch`
    /// 5. Every pending ref must resolve via `source.record()` → else `PendingUnresolvable`
    ///    (SPEC B-22 guard 6); corpus publication replaces references with subsumed
    ///    markers and sentinels for listed IDs that remain unresolved.
    /// 6. Both restores must succeed → else `NoCountsRow` (the counts row
    ///    changed after routing checked it)
    ///
    /// On all guards passing:
    ///   - reconstructs TWO fresh instances (serving + accumulator)
    ///   - restores counts into both from the durable store
    ///   - folds each pending ref's effective_dense_text into both
    ///   - finalizes serving
    ///   - publishes basis + updated counts at the caller's `now_millis`
    ///     (basis in seconds, counts in milliseconds) + deletes ONLY the folded pending refs;
    ///     with `staged`, the basis row is staged there instead of committed
    ///   - installs the finalized serving provider
    ///   - returns `Ok(Some(CountsRestore))` when `pending` is empty (zero folds),
    ///     or `Ok(Some(CountsDeltaFold { folded }))` when pending is non-empty
    pub(super) fn try_counts_path_for_job(
        &self,
        job: &ProviderTrainingJob,
        all_ids: &[CorpusContentId],
        _indexed_count: usize,
        now_millis: i64,
        staged: Option<&mut StagedBases>,
    ) -> CorpusKitResult<Option<TrainingPathDecision>> {
        let slot = &self.slots[job.slot_index];

        // Guard 1: the basis row must still exist. Routing already sent a slot
        // with no basis row to the corpus path as FirstTrain; this catches a row
        // removed after routing read it, with the same label.
        let basis_row = match self.basis_store.load(&job.model_id, &job.model_version)? {
            Some(b) => b,
            None => {
                let _ = self.record_path_decision(
                    &job.model_id,
                    TrainingPathDecision::Corpus(CorpusPathReason::FirstTrain),
                );
                return Ok(None);
            }
        };

        // Guard 2: finalize_from_counts() probe on a throwaway fresh instance.
        let capable = {
            let counts = slot.counts.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("counts lock poisoned in counts-path probe".into())
            })?;
            let state = counts.as_ref().ok_or_else(|| {
                CorpusKitError::StoreUnavailable(format!(
                    "counts accumulator absent for {} in counts-path probe",
                    job.model_id
                ))
            })?;
            let mut probe = state
                .accumulator
                .reconstruct_trainable_basis(&job.fresh_basis_blob)?;
            probe.finalize_from_counts()
        };
        if !capable {
            let _ = self.record_path_decision(
                &job.model_id,
                TrainingPathDecision::Corpus(CorpusPathReason::NotCountsCapable),
            );
            return Ok(None);
        }

        // Collect ALL references; pending = non-subsumed.
        let all_refs = self
            .counts_store
            .references(&job.model_id, &job.model_version)?;
        let pending: Vec<&PersistedCountsReference> =
            all_refs.iter().filter(|r| !r.is_subsumed()).collect();

        // Guard 3: only a non-empty pending delta requires fold safety on the
        // live accumulator. RI's float accumulation is order-sensitive, but an
        // empty delta folds nothing and can continue to the population guard.
        let fold_safe = {
            let counts = slot.counts.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable(
                    "counts lock poisoned in fold-safe probe".into(),
                )
            })?;
            let state = counts.as_ref().ok_or_else(|| {
                CorpusKitError::StoreUnavailable(format!(
                    "counts accumulator absent for {} in fold-safe probe",
                    job.model_id
                ))
            })?;
            state.accumulator.counts_delta_fold_safe()
        };
        if !pending.is_empty() && !fold_safe {
            let _ = self.record_path_decision(
                &job.model_id,
                TrainingPathDecision::Corpus(CorpusPathReason::DeltaNotFoldSafe),
            );
            return Ok(None);
        }

        // Guard 4: population check.
        //   basisRow.trained_chunk_count + pending.len() == all_ids.len()
        //   LHS: frozen base document count of the persisted basis row.
        //   RHS: live active-content-id count from the source.
        //   Every divergence is reject-safe: additions drive RHS > LHS+pending,
        //   removals drive LHS+pending > RHS. Both mean "corpus has changed since
        //   the last counts snapshot" → corpus path rebuilds cleanly.
        //   A direct training commits the basis and counts rows together. A
        //   reindex commits counts at training but writes its basis row in the
        //   publish transaction, so after a killed reindex the counts row can be
        //   ahead of this frozen base; the guard catches that only when the
        //   document counts differ.
        let expected = basis_row.trained_chunk_count + pending.len();
        if expected != all_ids.len() {
            let _ = self.record_path_decision(
                &job.model_id,
                TrainingPathDecision::Corpus(CorpusPathReason::PopulationMismatch),
            );
            return Ok(None);
        }

        // Local guard 5 (SPEC B-22 guard 6): all pending refs must resolve.
        // Otherwise corpus publication replaces refs with subsumed markers and
        // sentinels for listed IDs that remain unresolved.
        let mut pending_texts: Vec<String> = Vec::with_capacity(pending.len());
        for pref in &pending {
            match self.source.record(&pref.content_id)? {
                Some(record) => {
                    pending_texts.push(record.effective_dense_text().to_string());
                }
                None => {
                    let _ = self.record_path_decision(
                        &job.model_id,
                        TrainingPathDecision::Corpus(CorpusPathReason::PendingUnresolvable),
                    );
                    return Ok(None);
                }
            }
        }

        // ── All guards passed — execute the counts path ───────────────────────
        //
        // Reconstruct TWO fresh providers: `serving` (will be finalized and
        // installed) and `new_accumulator` (will replace the slot's counts state
        // and persist the updated accumulated statistics).
        let (mut serving, mut new_accumulator) = {
            let counts = slot.counts.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable(
                    "counts lock poisoned before counts-path restore".into(),
                )
            })?;
            let state = counts.as_ref().ok_or_else(|| {
                CorpusKitError::StoreUnavailable(format!(
                    "counts accumulator absent for {} before restore",
                    job.model_id
                ))
            })?;
            (
                state
                    .accumulator
                    .reconstruct_trainable_basis(&job.fresh_basis_blob)?,
                state
                    .accumulator
                    .reconstruct_trainable_basis(&job.fresh_basis_blob)?,
            )
        };

        // Restore base counts into both fresh instances from the durable store.
        let restored_serving = self.counts_store.restore_counts_into(
            serving.as_mut(),
            &job.model_id,
            &job.model_version,
        )?;
        let restored_acc = self.counts_store.restore_counts_into(
            new_accumulator.as_mut(),
            &job.model_id,
            &job.model_version,
        )?;
        if !restored_serving || !restored_acc {
            // Guard 6, the race guard: routing found the counts restorable
            // (`restore_misses` false), but the row was removed, invalidated or
            // rewritten in another codec version before this restore read it.
            // Same miss, same label; fall back to the corpus path.
            let _ = self.record_path_decision(
                &job.model_id,
                TrainingPathDecision::Corpus(CorpusPathReason::NoCountsRow),
            );
            return Ok(None);
        }

        // Fold every pending ref's text into both providers.
        for text in &pending_texts {
            serving.add_to_counts(text);
            new_accumulator.add_to_counts(text);
        }
        let folded = pending.len();

        if !serving.finalize_from_counts() {
            // Defensive guard: probe said true, post-restore said false.
            let _ = self.record_path_decision(
                &job.model_id,
                TrainingPathDecision::Corpus(CorpusPathReason::NotCountsCapable),
            );
            return Ok(None);
        }

        let basis_blob = serving.serialize_basis();
        let basis_digest = crate::content::content_digest_bytes(&basis_blob);
        let new_doc_count = basis_row.trained_chunk_count + folded;
        let vocab_size = new_accumulator.counts_vocabulary_size();

        // Publication: basis + updated counts + delete ONLY the folded pending refs.
        // Do NOT delete all references (corpus path does delete-all; counts path
        // deletes only the refs it folded, leaving subsumed refs untouched).
        // A staged caller gets the basis row back instead of its commit here.
        let commit_basis = staged.is_none();
        let basis_store = &self.basis_store;
        let counts_store = &self.counts_store;
        let new_basis_row = PersistedBasis {
            model_id: job.model_id.clone(),
            model_version: job.model_version.clone(),
            basis: basis_blob,
            trained_at_secs: now_millis / 1000,
            trained_chunk_count: new_doc_count,
        };
        let pending_content_ids: Vec<String> = pending
            .iter()
            .map(|r| r.content_id.clone())
            .collect();
        self.storage
            .transaction(persistence_kit::IsolationLevel::Serializable, &mut |txn| {
                let rows = txn.row_store();
                if commit_basis {
                    basis_store
                        .upsert_into(&new_basis_row, &rows)
                        .map_err(|e| persistence_kit::StorageError::BackendError {
                            underlying: format!("{e:?}"),
                        })?;
                }
                counts_store
                    .persist_counts_into(
                        new_accumulator.as_ref(),
                        &job.model_id,
                        &job.model_version,
                        new_doc_count,
                        vocab_size,
                        now_millis,
                        &rows,
                        // Counts-path publish: not the full retrain, so the
                        // invalidation sentinel stands.
                        false,
                    )
                    .map_err(|e| persistence_kit::StorageError::BackendError {
                        underlying: format!("{e:?}"),
                    })?;
                // Delete ONLY the folded pending refs — never delete-all here.
                for content_id in &pending_content_ids {
                    counts_store
                        .delete_reference_into(
                            &job.model_id,
                            &job.model_version,
                            content_id,
                            &rows,
                        )
                        .map_err(|e| persistence_kit::StorageError::BackendError {
                            underlying: format!("{e:?}"),
                        })?;
                }
                Ok(())
            })
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;

        // Install the finalized serving provider and update the in-memory slot.
        self.install_trained_basis(job.slot_index, serving, basis_digest, new_basis_row, staged);
        {
            let mut counts = slot.counts.lock().unwrap();
            *counts = Some(crate::corpus::CountsState {
                accumulator: new_accumulator,
                document_count: new_doc_count,
                vocab_anchor: vocab_size,
                growth_term_digests: BTreeSet::new(),
            });
        }

        // Zero pending → restore only (no folds), CountsRestore.
        // Non-zero pending → delta fold, CountsDeltaFold.
        // Both cases run through the identical publication path above; the win of
        // the counts path is ZERO TEXT PAGING, never skipped publication.
        if folded == 0 {
            Ok(Some(TrainingPathDecision::CountsRestore))
        } else {
            Ok(Some(TrainingPathDecision::CountsDeltaFold { folded }))
        }
    }
}
