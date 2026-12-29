// reindex_with_budget.rs: `Corpus::reindex_with_budget`, one function of 428 lines; it stays whole under the
// small-files conversion's no-logic-change rule.

use super::*;

impl Corpus {
    pub fn reindex_with_budget(&self, now_millis: i64, budget: &RetrainingBudget) -> CorpusKitResult<CorpusRetrainingReport> {
        let mut report = CorpusRetrainingReport::default();
        // Active chunks only: a source cleared by `remove` must NOT be re-embedded
        // back into recall by a (possibly auto-triggered) reindex.
        let chunks = if budget.max_documents == usize::MAX {
            self.active_chunks()?
        } else {
            let removed = self.removed_source_store.removed_ids()?;
            self.bundle_store.active_chunks_limited(
                budget.max_documents.saturating_add(1), &removed)?
        };
        // Basis training uses seconds; maintained counts and vector filing keep
        // the caller's milliseconds unchanged.
        let now_secs = now_millis / 1000;

        // Phase logging throughout: on a large corpus this call legitimately
        // runs tens of minutes (full basis retrain + full re-embed); without
        // log lines that is indistinguishable from a hang.
        eprintln!(
            "[corpus] reindex: start — {} active chunks, {} provider slots",
            chunks.len(),
            self.slots.len()
        );

        // Reset the training-path decision seam at the start of each pass so
        // prior reindex decisions do not bleed through to subsequent calls.
        {
            let mut decisions = self.training_path_decisions.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("training_path_decisions mutex poisoned".into())
            })?;
            decisions.clear();
        }

        // Phase 1 — train/restore each trainable slot.
        //
        // Two paths per slot:
        //
        //   COUNTS PATH: available when
        //     (a) finalizeFromCounts() on a fresh empty instance returns true, AND
        //     (b) countsDeltaFoldSafe() returns true (RI returns false because f32
        //         running sums are not commutative, and ingest-arrival order cannot
        //         be proven equal to activeChunks() order; LSA returns false).
        //   When both hold AND the population guard passes, we restore from the
        //   persisted counts snapshot without re-reading any corpus text. Neither
        //   default provider opts in, so every slot takes the corpus path.
        //   CORPUS PATH (RI / LSA always; a counts-capable slot when a guard rejects):
        //   Trains a fresh basis on the full active-chunk text snapshot. It also rebuilds
        //   the counts accumulator from the same active texts (see the heal below), so
        //   `persist_maintained_counts` persists an exact snapshot rather than a stale
        //   monotonic accumulator.
        //
        // Counts-path slots are processed sequentially (fast — DB reads only).
        // Corpus-path slots are fanned out to parallel threads.
        let mut corpus_path_indices: Vec<(usize, CorpusPathReason)> = Vec::new();

        for slot_index in 0..self.slots.len() {
            let slot = &self.slots[slot_index];
            let Some(fresh_blob) = slot.fresh_basis_blob.as_ref() else {
                continue; // non-trainable — skip
            };

            // Read model_version from the slot handle FIRST (before the counts
            // lock) to avoid acquiring both locks simultaneously.
            let model_version = Self::slot_model_version(slot)?;

            // Probe capability and population from the counts accumulator.
            //
            // Two conditions must BOTH hold for the counts path:
            //   (a) finalizeFromCounts() on an empty fresh instance returns true.
            //       Checked via a throwaway reconstruction so the accumulator is
            //       not mutated. (RI → true; LSA → false.)
            //   (b) countsDeltaFoldSafe() returns true.
            //       (RI → false — RI fold order is not commutative; LSA → false.)
            let (capable, fold_safe, doc_count) = {
                let guard = slot.counts.lock().map_err(|_| {
                    CorpusKitError::StoreUnavailable(
                        "counts accumulator lock poisoned in reindex probe".into(),
                    )
                })?;
                let state = match guard.as_ref() {
                    Some(s) => s,
                    None => {
                        corpus_path_indices
                            .push((slot_index, CorpusPathReason::NoCountsRow));
                        continue;
                    }
                };
                // Probe via throwaway fresh instance — does not touch the accumulator.
                let mut probe = state.accumulator.reconstruct_trainable_basis(fresh_blob)?;
                let capable = probe.finalize_from_counts();
                let fold_safe = probe.counts_delta_fold_safe();
                (capable, fold_safe, state.document_count)
            };

            if !capable {
                corpus_path_indices.push((slot_index, CorpusPathReason::NotCountsCapable));
                continue;
            }
            if !fold_safe {
                // RI: the live accumulator folds counts in ingest-arrival order;
                // a from-scratch train uses activeChunks() order. RI is float-
                // order-sensitive, so these two fold orders cannot be proven
                // equivalent — the standalone path cannot safely restore from the
                // live accumulator. No pending delta exists here; the issue is
                // provenance of the maintained counts' fold order.
                corpus_path_indices.push((slot_index, CorpusPathReason::FoldOrderProvenanceUnknown));
                continue;
            }

            // Population guard (standalone):
            //   LHS: state.document_count — monotonic fold anchor, incremented by
            //        corpus/record_committed_window.rs fold_chunks_into_counts (`state.document_count += chunks.len()`),
            //        never decremented; restored across reopen from the persisted row
            //        written by persist_maintained_counts.
            //   RHS: active_chunks() count — excludes removed sources.
            //   These are DIFFERENT populations whose every divergence is reject-safe:
            //   a removed-after-fold source drives LHS > RHS → corpus path heals;
            //   a removed-then-reingested source also drives LHS > RHS → corpus path.
            //   Do NOT describe them as the same population.
            if doc_count != chunks.len() {
                corpus_path_indices
                    .push((slot_index, CorpusPathReason::PopulationMismatch));
                continue;
            }

            // ── Counts path ───────────────────────────────────────────────────
            // Step 1: flush the live accumulator to storage so the subsequent
            // store-read sees a consistent snapshot.
            {
                let guard = slot.counts.lock().map_err(|_| {
                    CorpusKitError::StoreUnavailable(
                        "counts accumulator lock poisoned at flush".into(),
                    )
                })?;
                let state = guard.as_ref().ok_or_else(|| {
                    CorpusKitError::StoreUnavailable(
                        "counts accumulator vanished between probe and flush".into(),
                    )
                })?;
                self.counts_store.persist_counts_into(
                    state.accumulator.as_ref(),
                    &slot.model_id,
                    &model_version,
                    state.document_count,
                    state.accumulator.counts_vocabulary_size(),
                    now_millis,
                    &self.storage.row_store(),
                    // Reindex slot commit: leaves clearing the sentinel to the
                    // full-corpus retrain path.
                    false,
                )?;
            }

            // Step 2: reconstruct a fresh provider and restore counts from the
            // STORE. The restore path prefers v4 term rows and falls back to the
            // blob — we do not reimplement that choice.
            let mut serving = {
                let guard = slot.counts.lock().map_err(|_| {
                    CorpusKitError::StoreUnavailable(
                        "counts accumulator lock poisoned at restore".into(),
                    )
                })?;
                let state = guard.as_ref().ok_or_else(|| {
                    CorpusKitError::StoreUnavailable(
                        "counts accumulator vanished before restore".into(),
                    )
                })?;
                state.accumulator.reconstruct_trainable_basis(fresh_blob)?
            };
            let restored = self.counts_store.restore_counts_into(
                serving.as_mut(),
                &slot.model_id,
                &model_version,
            )?;
            if !restored {
                // Two causes for restored == false:
                //   1. The counts row was deleted between flush and restore
                //      (a race or a concurrent upgrade).
                //   2. The row exists but carries the migration-invalidation
                //      sentinel (an empty blob written by `mootx01 upgrade` to
                //      signal that the stale per-provider blob has been cleared).
                //      The upgrade also sets the reindex latch, so the next
                //      open-and-train cycle will rebuild the counts.
                // In both cases, CorpusPathReason::NoCountsRow is the correct
                // report: the provider has no usable counts. The reason set is shared
                // with the Swift port, so no Rust-only variant is added.
                corpus_path_indices.push((slot_index, CorpusPathReason::NoCountsRow));
                continue;
            }

            // Step 3: finalize the serving basis from the restored counts.
            if !serving.finalize_from_counts() {
                // Defensive: probe said true; guard against a corrupted blob.
                corpus_path_indices
                    .push((slot_index, CorpusPathReason::NotCountsCapable));
                continue;
            }

            // Step 4: serialize before moving serving into the handle.
            let basis_blob = serving.serialize_basis();
            let basis_digest =
                crate::content::content_digest_bytes(&basis_blob);

            // Step 5: install the finalized provider.
            {
                let mut handle = slot.handle.lock().map_err(|_| {
                    CorpusKitError::StoreUnavailable(
                        "provider handle lock poisoned at install".into(),
                    )
                })?;
                *handle = ProviderHandle::Trainable(serving);
            }
            // Update the cached basis digest so backfill coverage reads it correctly.
            *slot.basis_digest.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("basis digest lock poisoned".into())
            })? = basis_digest;

            // Step 6: persist basis with trainedChunkCount = active chunk count.
            self.basis_store.upsert(&PersistedBasis {
                model_id: slot.model_id.clone(),
                model_version: model_version.clone(),
                basis: basis_blob,
                trained_at_secs: now_secs,
                trained_chunk_count: chunks.len(),
            })?;

            // Record decision: CountsRestore. Standalone reindex has no pending
            // delta refs (the live accumulator IS the full folded history).
            {
                let mut decisions = self.training_path_decisions.lock().map_err(|_| {
                    CorpusKitError::StoreUnavailable(
                        "training_path_decisions lock poisoned".into(),
                    )
                })?;
                decisions.insert(
                    slot.model_id.clone(),
                    TrainingPathDecision::CountsRestore,
                );
            }

            eprintln!(
                "[corpus] reindex: slot {} took counts path (restore), {} chunks",
                slot.model_id,
                chunks.len()
            );
            report.completed_model_ids.push(slot.model_id.clone());
        }

        // Corpus-path slots: fan out to parallel training threads (same as the
        // pre-Part-3 path). Each thread trains a FRESH basis from scratch so
        // train_on_corpus's additive semantics start clean.
        let corpus_indices_only: Vec<usize> =
            corpus_path_indices.iter().map(|(i, _)| *i).collect();
        if !corpus_indices_only.is_empty() {
            let attempts = std::thread::scope(|scope| -> CorpusKitResult<Vec<(String, RetrainingOutcome)>> {
                let chunks_ref = &chunks;
                let mut handles = Vec::new();
                for &slot_index in &corpus_indices_only {
                    handles.push(scope.spawn(move || {
                        let outcome = self.train_and_persist_basis_with_budget(slot_index, chunks_ref, now_secs, budget)?;
                        Ok((self.slots[slot_index].model_id.clone(), outcome))
                    }));
                }
                eprintln!(
                    "[corpus] reindex: training {} corpus-path slots concurrently over {} texts",
                    handles.len(),
                    chunks_ref.len()
                );
                let mut outcomes = Vec::new();
                for h in handles { outcomes.push(h.join().expect("slot train thread panicked")?); }
                Ok(outcomes)
            })?;
            for (model_id, outcome) in attempts {
                match outcome {
                    RetrainingOutcome::Completed => report.completed_model_ids.push(model_id),
                    RetrainingOutcome::Skipped(reason) => { report.skipped_model_ids.insert(model_id, reason); }
                }
            }
        }

        // Heal: for every corpus-path slot, rebuild a FRESH counts
        // accumulator by folding the active chunk texts in activeChunks() order.
        // This replaces a potentially-stale monotonic accumulator (which includes
        // removed-source counts) with an exact snapshot matching the retrained
        // basis. The tail `persist_maintained_counts` call then persists this
        // healed exact state. Without this heal, a reindex after a source removal
        // would persist accumulator counts that included the removed source's
        // contributions — the next reindex's population guard would pass
        // incorrectly and the restored basis would mismatch the corpus.
        for (slot_index, reason) in &corpus_path_indices {
            let slot = &self.slots[*slot_index];
            if report.skipped_model_ids.contains_key(&slot.model_id) { continue; }
            let Some(fresh_blob) = slot.fresh_basis_blob.as_ref() else {
                continue;
            };
            // Reconstruct a fresh accumulator and fold all active chunk texts.
            let mut fresh_acc = {
                let guard = slot.counts.lock().map_err(|_| {
                    CorpusKitError::StoreUnavailable(
                        "counts accumulator lock poisoned at F-2 heal".into(),
                    )
                })?;
                let state = guard.as_ref().ok_or_else(|| {
                    CorpusKitError::StoreUnavailable(
                        "counts accumulator absent at F-2 heal".into(),
                    )
                })?;
                state.accumulator.reconstruct_trainable_basis(fresh_blob)?
            };
            for chunk in &chunks {
                fresh_acc.add_to_counts(&chunk.text);
            }
            let fresh_vocab = fresh_acc.counts_vocabulary_size();
            // Replace the slot's counts state with the healed accumulator.
            let mut guard = slot.counts.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable(
                    "counts accumulator lock poisoned at F-2 heal replace".into(),
                )
            })?;
            *guard = Some(CountsState {
                accumulator: fresh_acc,
                document_count: chunks.len(),
                vocab_anchor: fresh_vocab,
                growth_term_digests: std::collections::BTreeSet::new(),
            });

            // Record decision: Corpus(reason).
            {
                let mut decisions = self.training_path_decisions.lock().map_err(|_| {
                    CorpusKitError::StoreUnavailable(
                        "training_path_decisions lock poisoned at record".into(),
                    )
                })?;
                decisions.insert(
                    slot.model_id.clone(),
                    TrainingPathDecision::Corpus(reason.clone()),
                );
            }
        }

        eprintln!("[corpus] reindex: training complete — bases persisted");

        // STALE-VECTOR CLEANUP FOR NON-TRAINABLE SLOTS: Because non-trainable slots
        // never reach reembed_chunks (which calls replace_model_vectors and thus clears
        // the model's whole vector set before re-inserting), their rows for REMOVED
        // sources must be pruned here, before the loop. Without this step, vectors for
        // sources removed while the non-trainable slot was not held (or removed via a
        // corpus opened without this slot) survive indefinitely — the hard-delete
        // contract would be broken. Trainable slots self-clean via replace_model_vectors
        // (which inserts only active chunks), so this cleanup is non-trainable-only.
        let non_trainable_model_ids: Vec<String> = self
            .slots
            .iter()
            .filter(|s| s.fresh_basis_blob.is_none())
            .map(|s| s.model_id.clone())
            .collect();
        if !non_trainable_model_ids.is_empty() {
            let removed_ids = self.removed_source_store.removed_ids()?;
            for source_id in &removed_ids {
                let removed_chunks = self.bundle_store.chunks_for_source(source_id, None)?;
                for chunk in &removed_chunks {
                    for model_id in &non_trainable_model_ids {
                        self.vector_store
                            .delete_all_vectors(&chunk.id.to_string(), model_id)
                            .map_err(|e| CorpusKitError::StoreUnavailable(format!(
                                "reindex: non-trainable stale-vector cleanup failed \
                                 for chunk {} model {}: {:?}",
                                chunk.id, model_id, e
                            )))?;
                    }
                }
            }
            eprintln!(
                "[corpus] reindex: pruned stale vectors for {} removed sources \
                 across {} non-trainable slot(s)",
                removed_ids.len(),
                non_trainable_model_ids.len(),
            );
        }

        for slot_index in 0..self.slots.len() {
            if report.skipped_model_ids.contains_key(&self.slots[slot_index].model_id) { continue; }
            // Skip non-trainable providers: fresh_basis_blob.is_none() means no
            // factory blob → item-local deterministic output → basis-invariant vectors.
            // Re-embedding them on every reindex is wasted work. Stale-vector cleanup for
            // removed sources was already handled above, before this loop.
            if self.slots[slot_index].fresh_basis_blob.is_none() {
                eprintln!(
                    "[corpus] reindex: skipping re-embed for non-trainable slot {} \
                     (vectors are basis-invariant; stale rows already pruned above)",
                    self.slots[slot_index].model_id,
                );
                continue;
            }
            eprintln!(
                "[corpus] reindex: re-embedding {} chunks (slot {}/{})",
                chunks.len(),
                slot_index + 1,
                self.slots.len()
            );
            self.reembed_chunks(slot_index, &chunks, now_millis)?;
        }

        // Persist the maintained counts + growth anchors after the refresh. The
        // accumulators were kept current by the ingest fold path; persisting here
        // re-anchors the growth trigger to the just-reindexed state.
        self.persist_maintained_counts(now_millis)?;

        // The serving basis is not released here. The serving providers have no
        // on-demand reconstruction from BasisStore, so clearing the live vocab would
        // make embeds return zero vectors. The ~2GB vocab stays resident in RAM.

        eprintln!(
            "[corpus] reindex: complete — {} chunks re-embedded across {} slots",
            chunks.len(),
            self.slots.len()
        );
        report.completed_model_ids.sort();
        Ok(report)
    }
}
