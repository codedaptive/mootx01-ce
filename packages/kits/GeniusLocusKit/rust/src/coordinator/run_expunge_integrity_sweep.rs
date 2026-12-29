//! `EstateCoordinator::run_expunge_integrity_sweep`: Detect and remediate tombstoned drawers that
//! lack a sealed audit event.
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    // MARK: - run_expunge_integrity_sweep

    /// Detect and remediate tombstoned drawers that lack a sealed audit event.
    ///
    /// This maintenance function closes two gap scenarios that the expunge §B-2a
    /// path cannot handle inline:
    ///
    ///   1. **Crash window**: the process exited between step 1 (tombstone) and
    ///      step 3 (audit seal). The row is tombstoned and scrubbed but has no
    ///      audit record, making its expunge history invisible.
    ///
    ///   2. **Double-failure**: both the step-2 cross-kit delete and the
    ///      orphan-seal write failed in the same expunge call. The `expunge`
    ///      verb already returns the folded error; this sweep detects the
    ///      resulting audit-less tombstoned row on the next maintenance pass and
    ///      re-attempts remediation.
    ///
    /// For each tombstoned row without a "tombstone" or "expungeOrphan" audit:
    ///   - Re-attempt the cross-kit vector+corpus delete. This includes:
    ///       * corpus.remove_content — scrubs BM25 + semantic-embedding index
    ///       * VectorStore.delete_all_vectors(distillation-features-v1) — scrubs
    ///         the structural fingerprint lane (unconditional on corpus presence)
    ///       * VectorStore.delete_span_vectors(encoder model id) for every
    ///         `encoder_models` registry id plus the registered encoder — scrubs
    ///         the int8 span rows the span-encode duty wrote (unconditional on
    ///         corpus presence)
    ///       * VectorStore.delete_all_vectors(corpus model id) — scrubs the
    ///         semantic embedding lane (requires corpus for model id)
    ///   - On success: seal a "tombstone" success audit (`seal_expunge_audit`).
    ///   - On failure: seal an "expungeOrphan" audit (`seal_expunge_orphan_audit`).
    ///
    /// The sweep result is always `Ok(result)` as long as the orphan-query
    /// succeeds; per-row remediation failures are collected in
    /// `result.per_row_errors` without blocking other rows. Only a fatal
    /// query failure (the underlying `tombstoned_rows_without_expunge_audit`
    /// store call fails) returns `Err`.
    ///
    /// `now` must be a deterministic epoch-millisecond timestamp supplied by
    /// the caller — never derived from the system clock inside this function.
    ///
    /// ## Call this function:
    ///   - On startup, after registering the Corpus and VectorStore for a
    ///     re-opened estate (so the cross-kit re-delete has the registered kit).
    ///   - On demand from the maintenance/admin plane.
    ///
    /// ## What it does NOT do:
    ///   - Does not alter active (non-tombstoned) drawers.
    ///   - Does not re-tombstone already-tombstoned rows.
    ///   - Does not seal a second audit for rows that already have one.
    pub fn run_expunge_integrity_sweep(
        &self,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<ExpungeIntegritySweepResult, GeniusLocusKitError> {
        let estate = self.estate_for(handle)?;

        // Query for tombstoned rows without a tombstone/expungeOrphan audit.
        // A query failure is fatal — we cannot enumerate the orphan set.
        let orphaned_rows = estate
            .tombstoned_rows_without_expunge_audit()
            .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!(
                    "expunge integrity sweep: orphan-query failed for estate {}: {}",
                    uuid_to_str(&handle.estate_uuid),
                    e
                ),
            })?;

        if orphaned_rows.is_empty() {
            // No-op: every tombstoned row already has an audit. Common case
            // on a healthy estate; zero work done.
            return Ok(ExpungeIntegritySweepResult::default());
        }

        let corpus = self.corpus_for(handle);
        let vector_store = self.vector_store_for(handle);
        let mut result = ExpungeIntegritySweepResult::default();

        for drawer in &orphaned_rows {
            let row_id = &drawer.id;

            // Re-attempt the cross-kit vector+corpus delete (step 2 of the
            // original §B-2a expunge). Same logic as the normal expunge step 2:
            // corpus.remove_content scrubs chunk text + clears BM25+vector
            // index entries; VectorStore.delete_all_vectors clears the resident
            // in-memory bitmap for each lane.
            //
            // The distillation-features-v1 lane is scrubbed FIRST, UNCONDITIONAL
            // on the corpus handle — the structural fingerprint lane is independent
            // of the semantic embedding lane, and an orphaned fingerprint leaks a
            // content-derived signature past the destruction contract
            // (GENIUSLOCUSKIT_SPEC § B-2b step 3a).
            // Mirrors the ordering in the main expunge path (GENIUSLOCUSKIT_SPEC § B-2a step 2).
            //
            // When neither corpus nor vectorStore is registered (locusOnly estate),
            // no cross-kit cleanup is needed — the audit gap is closed below
            // without attempting a delete.
            let delete_result: Result<(), String> = (|| {
                if corpus.is_none() && vector_store.is_none() {
                    // locusOnly estate — no cross-kit stores registered.
                    // The audit gap is closed below as remediated.
                    return Ok(());
                }
                if let Some(ref c) = corpus {
                    // Clear derived state (no second copy
                    // exists to scrub — the Drawer row is the only text home).
                    c.remove_content(row_id, now)
                        .map_err(|e| format!("corpus.remove_content failed: {}", e))?;
                }
                if let Some(ref vs) = vector_store {
                    // Distillation lane scrub: the distillation-features-v1 entry
                    // is keyed by the SOURCE drawer id. Unconditional on corpus —
                    // the lane exists independently of the semantic embedding lane.
                    // Runs before the corpus-model delete so the fingerprint lane
                    // is scrubbed even when the corpus-less branch below would
                    // fail the semantic-lane delete.
                    vs.delete_all_vectors(
                        row_id,
                        crate::brain::fingerprint_lane::DISTILLATION_LANE_MODEL_ID,
                    )
                    .map_err(|e| {
                        format!(
                            "VectorStore.delete_all_vectors(distillation-features-v1) failed: {:?}",
                            e
                        )
                    })?;
                    // SECURITY: encoder-lane scrub, same invariant as the live
                    // expunge step 2 — the crash-window row's int8 span rows
                    // live under the encoder model id(s), which neither the
                    // distillation nor the corpus-model delete reaches.
                    // Unconditional on the corpus handle.
                    self.scrub_encoder_lanes(handle, vs, row_id)
                        .map_err(|e| e.to_string())?;
                    if let Some(ref c) = corpus {
                        let model_id = c.model_id();
                        vs.delete_all_vectors(row_id, &model_id)
                            .map_err(|e| format!("VectorStore.delete_all_vectors failed: {:?}", e))?;
                    } else {
                        // Standalone VectorStore without Corpus: model_id unavailable.
                        // The delete cannot complete; this row remains orphaned.
                        // Mirrors the live expunge path (§B-2a), which raises
                        // crossKitVectorDeleteFailed in the same scenario.
                        return Err(format!(
                            "standalone VectorStore registered without a Corpus for row {} \
                             — model_id unavailable for deleteAllVectors; \
                             manual cleanup required",
                            row_id
                        ));
                    }
                }
                Ok(())
            })();

            // In both the success and failure cases, seal a synthetic
            // "expungeOrphan" audit. The original step-1 gate event was lost
            // (crash window); we cannot reconstruct it to seal a "tombstone"
            // success audit. An "expungeOrphan" event is accurate: the row is
            // tombstoned, content is gone, and the vector embedding state is
            // documented by the sweep result (remediated or still-orphaned).
            // Audit consumers can distinguish sweep-remediated from live-orphaned
            // by correlating this event with the sweep result telemetry.
            match delete_result {
                Ok(()) => {
                    // Re-delete succeeded: vector embedding removed.
                    match estate.seal_expunge_orphan_audit_synthetic(row_id, now) {
                        Ok(()) => result.remediated_count += 1,
                        Err(seal_err) => {
                            result.per_row_errors.push(format!(
                                "{}: re-delete succeeded but sweep audit-seal failed: {}",
                                row_id, seal_err
                            ));
                        }
                    }
                }
                Err(delete_err) => {
                    // Re-delete also failed: vector embedding still orphaned.
                    match estate.seal_expunge_orphan_audit_synthetic(row_id, now) {
                        Ok(()) => result.orphaned_count += 1,
                        Err(seal_err) => {
                            result.per_row_errors.push(format!(
                                "{}: re-delete failed ({}); sweep audit-seal also failed: {}",
                                row_id, delete_err, seal_err
                            ));
                        }
                    }
                }
            }
        }

        Ok(result)
    }
}
