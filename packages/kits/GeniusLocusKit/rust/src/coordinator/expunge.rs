//! `EstateCoordinator::expunge`: Tombstone a drawer, zeroize its content, and purge its vector
//! embedding(s) from SynapseKit/CorpusKit.
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    // MARK: - expunge

    /// Tombstone a drawer, zeroize its content, and purge its vector
    /// embedding(s) from SynapseKit/CorpusKit. Raises
    /// `VerbError::ExpungeNotConfirmed` at the boundary when `confirmation`
    /// is false (the substrate is not reached).
    ///
    /// Executes in two steps:
    ///
    /// **Step 1 — Storage expunge (LocusKit):** tombstones the drawer row,
    /// zeroes its content, and seals a sealed audit event. Failure raises
    /// `VerbDispatchError` and the cross-kit step is not attempted.
    ///
    /// **Step 2 — Cross-kit vector delete (GLK orchestration, fail-closed):**
    /// when a `Corpus` is registered for the estate, calls `Corpus::remove`
    /// to purge BM25 index entries and all vector embeddings. When a
    /// standalone `VectorStore` is also registered (`.glk` estate), additionally
    /// calls `VectorStore::delete_all_vectors` to invalidate the standalone
    /// store's resident slot. Failure raises
    /// `VerbError::CrossKitVectorDeleteFailed` — the storage expunge already
    /// succeeded, but a vector orphan must not be silently swallowed.
    ///
    /// When no Corpus or VectorStore is registered (`.locusOnly`), Step 2 is a
    /// no-op.
    /// Expunge a drawer: tombstone storage, scrub content, then delete cross-kit
    /// vectors — sealing the success audit only after ALL steps succeed.
    ///
    /// The §B-2a audit-seal ordering is enforced here:
    ///   Step 1 — LocusKit storage expunge (validate, tombstone, scrub; NO seal).
    ///   Step 2 — Cross-kit vector delete (fail-closed).
    ///   Step 3 — Seal success audit (only on step-2 success).
    ///   On step-2 failure — seal an "expungeOrphan" audit, then throw.
    ///
    /// Sealing only after step 2 keeps a failed vector delete from leaving a
    /// false "expunge succeeded" record in the audit log.
    ///
    /// Direct LocusKit callers (bypassing GLK) use `estate.expunge` with the default `seal_audit: true`.
    ///
    /// **The caller's unlock (LOCUSKIT_SPEC § B-8c):**
    /// `sensitivity_ceiling` goes down to the storage tombstone, which reads
    /// each record's tier, read up, inside its own transaction. A record above
    /// the unlock is skipped and counted in
    /// `ExpungeVerbOutcome::skipped_above_unlock`, never a not-found error. A
    /// skipped target ends the verb after step 1: nothing was written, so no
    /// vector, checkpoint or dataset table is touched and no audit is sealed.
    /// Callers with no explicit unlock (the consolidation defrag) pass
    /// `Elevated`; the ARIA door passes the caller's own maximum sensitivity.
    /// `exportable_only` is the caller's exportable-only posture,
    /// the other half of its unlock: when true, a record that is not public is
    /// skipped and counted in `ExpungeVerbOutcome::skipped_not_exportable`.
    /// The ARIA door has no exportable-only setting and passes `false`.
    ///
    /// **Partial outcome (SPEC B-8b):** the storage expunge refuses
    /// some lineage siblings within the unlock (ever accepted (LocusKit S-3), an id
    /// that is not a hyphenated UUID, or refused by the gate (a corrupt row
    /// only)) and preserves them byte-identical. The returned
    /// `ExpungeVerbOutcome` names those refused members; step 2 deletes vectors ONLY for members that were actually
    /// scrubbed, so a refused sibling keeps both its content and its vector
    /// (deleting the vector of a surviving row would make it readable by id
    /// but invisible to search — a third inconsistent state). An expunge
    /// that refused a sibling is not a success, and a caller that
    /// summarises it as one is the defect.
    pub fn expunge(
        &self,
        handle: &EstateHandle,
        row_id: &str,
        reason: &str,
        confirmation: bool,
        now: i64,
        sensitivity_ceiling: locus_kit::adjectives::AdjectiveSensitivity,
        exportable_only: bool,
    ) -> Result<ExpungeVerbOutcome, VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        if !confirmation {
            return Err(VerbError::ExpungeNotConfirmed {
                row_id: row_id.to_string(),
            }
            .into());
        }

        let estate = self.estate_for_verb(handle)?;

        // Step 0.5 — Pre-read for the dataset cascade.
        //
        // The storage expunge (step 1) zeroes the content blob, so any
        // DatasetHandleContent JSON must be decoded BEFORE tombstoning. An
        // absent row or a non-dataset kind yields None; step 1 will surface
        // DrawerNotFound if the row genuinely doesn't exist. A pre-read that
        // ERRORS does not reach here; it is remapped and returned below
        // (fail-closed). The pre-read decides nothing about access: the
        // caller's unlock is checked by the storage tombstone inside its own
        // transaction (LOCUSKIT_SPEC § B-8c), and the cascade below runs only
        // when that tombstone scrubbed the target.
        let pre_read_drawer: Option<Drawer> = estate
            .drawer_by_id(row_id)
            .map_err(|e| VerbDispatchError::from(remap("expunge", &uuid_to_str(&handle.estate_uuid), e)))?;

        let dataset_id_to_erase: Option<uuid::Uuid> = pre_read_drawer.and_then(|d| {
            // ContentKind is imported at the top of coordinator.rs (`use super::*`).
            if d.content_kind() != ContentKind::Dataset {
                return None;
            }
            locus_kit::dataset_handle::DatasetHandleContent::decode(&d.content)
                .ok()
                .map(|h| h.dataset_id)
        });

        // The pre-erase content snapshot for the wing-lexicon fold. The set
        // the fold runs over is the outcome's `scrubbed_ids`, so a sibling
        // filed between this read and the expunge's transaction is erased
        // but has no snapshot here, and its lexicon terms are not folded out
        // (open ruling R-LEX).
        let prior_lineage = estate.lineage_chain(row_id)
            .map_err(|e| remap("expunge", &uuid_to_str(&handle.estate_uuid), e))?;
        let prior_ids = if prior_lineage.is_empty() { vec![row_id.to_string()] } else { prior_lineage };
        let mut prior_by_id = std::collections::HashMap::new();
        for id in &prior_ids {
            if let Some(row) = estate.drawer_by_id(id)
                .map_err(|e| remap("expunge", &uuid_to_str(&handle.estate_uuid), e))? {
                prior_by_id.insert(id.clone(), row);
            }
        }

        // Step 1 — LocusKit storage expunge with deferred audit seal.
        // The full ExpungeOutcome comes back: the gate-produced AuditEvent
        // (held unsealed until step 2 confirms the cross-kit delete, §B-2a),
        // the count of records skipped above the caller's unlock (read up,
        // inside the transaction), the ids of siblings within the unlock left
        // untouched — refused as ever accepted (LocusKit S-3, SPEC B-8b), refused for
        // an id that is not a UUID, or refused by the gate (a corrupt row
        // only) — and the ids it scrubbed. A target within the unlock that
        // was ever accepted returns the error here, before any vector is
        // touched (LocusKit S-3 protects the row).
        let storage_outcome = estate
            .expunge(row_id, reason, confirmation, now, false, sensitivity_ceiling, exportable_only)
            .map_err(|e| remap("expunge", &uuid_to_str(&handle.estate_uuid), e))?;
        let skipped_above_unlock = storage_outcome.skipped_above_unlock;
        let skipped_not_exportable = storage_outcome.skipped_not_exportable;
        let refused_sibling_ids = storage_outcome.refused_sibling_ids;
        // A target outside the caller's unlock (above its tier, or not public
        // under its exportable-only posture) was skipped: nothing was
        // written, so there is nothing to delete, cascade or seal. The skip is
        // a count in the outcome, never an error (LOCUSKIT_SPEC § B-8c).
        if storage_outcome.scrubbed_ids.is_empty() {
            return Ok(ExpungeVerbOutcome {
                refused_sibling_ids, skipped_above_unlock, skipped_not_exportable, tombstoned_count: 0,
            });
        }
        // The storage tombstone always returns the unsealed event when it
        // scrubbed the target; none beside a non-empty scrubbed set is a
        // contract violation in the store, surfaced as an error, never
        // swallowed.
        let unsealed_event = storage_outcome.event.ok_or_else(|| {
            VerbDispatchError::from(remap(
                "expunge",
                &uuid_to_str(&handle.estate_uuid),
                LocusKitError::DatabaseUnavailable(
                    "expunge scrubbed the target without an unsealed audit event".to_string(),
                ),
            ))
        })?;
        // The members the storage expunge actually scrubbed, as its own
        // transaction read the lineage: the target, then
        // each scrubbed sibling. Every cross-kit delete below fans out over
        // this set and never re-reads the lineage, so a sibling filed after
        // the expunge committed keeps its vectors and checkpoint with its row.
        let scrubbed_ids = storage_outcome.scrubbed_ids;

        // Step 1.5 — Fact-extraction checkpoint cleanup. Best-effort and
        // independent of corpus/vector_store registration: a retained
        // checkpoint (QueueKit's "fact-extraction-checkpoints" stream) holds
        // domain evidence — GroundedFactCandidate evidence quotes — keyed by
        // source drawer id. The fact-extraction debt scan that would
        // otherwise revisit and clean up a source's checkpoint excludes
        // tombstoned drawers, so an un-deleted row for an expunged source is
        // retained forever with no future pass that will ever look at it
        // again. Runs for every lineage member the storage expunge actually
        // scrubbed (`scrubbed_ids`, the set step 2 below uses too).
        // A checkpoint-store failure here must never abort the erase that
        // already committed — logged and swallowed, matching the orphan-audit
        // posture in step 2.
        {
            match self.fact_checkpoints(handle) {
                Ok(checkpoints) => {
                    let stream = crate::brain::fact_extraction_workflow::stream();
                    for delete_id in &scrubbed_ids {
                        let id = crate::brain::fact_extraction_workflow::work_id(delete_id);
                        if let Err(error) = checkpoints.delete(&id, &stream) {
                            eprintln!(
                                "expunge fact-extraction checkpoint cleanup failed — rowID={row_id} estate={} error={error:?}",
                                uuid_to_str(&handle.estate_uuid)
                            );
                        }
                    }
                }
                Err(error) => {
                    eprintln!(
                        "expunge fact-extraction checkpoint cleanup failed — rowID={row_id} estate={} error={error:?}",
                        uuid_to_str(&handle.estate_uuid)
                    );
                }
            }
        }

        // Step 2 — Cross-kit vector delete (fail-closed; must not be silent).
        //
        // GLK is the composition layer responsible for coordinating the cross-kit
        // vector delete on expunge (GENIUSLOCUSKIT_SPEC §B-2a).
        let corpus = self.corpus_for(handle);
        let vector_store = self.vector_store_for(handle);

        if corpus.is_some() || vector_store.is_some() {
            // The cross-kit vector delete fans out to every lineage member the
            // storage expunge scrubbed, not just the head row. Each member may
            // carry its own Corpus and VectorStore entries (BM25 postings,
            // semantic embeddings, distillation-lane fingerprints) that must
            // also be deleted — otherwise those entries leak content-derived
            // representations past the destruction contract.
            //
            // Scrub scope (SPEC B-8b): the set is the outcome's
            // `scrubbed_ids` (the head, then each scrubbed sibling), read by
            // the expunge inside its own transaction. A
            // refused sibling's content survives byte-identical, so its vector
            // must survive too; deleting it would leave the row readable by id
            // but invisible to search.
            let ids_to_delete = &scrubbed_ids;

            let step2_result: Result<(), VerbDispatchError> = (|| {
                if vector_store.is_some() {
                    self.remove_container_centroid_sources(handle, ids_to_delete, now)
                        .map_err(|e| VerbError::CrossKitVectorDeleteFailed { row_id: row_id.into(), reason: e.to_string() })?;
                }
                for delete_id in ids_to_delete {
                    self.fold_wing_lexicon_mutation(handle, prior_by_id.get(delete_id), None, now)
                        .map_err(|e| VerbError::CrossKitVectorDeleteFailed { row_id: delete_id.clone(), reason: e.to_string() })?;
                    if let Some(ref c) = corpus {
                        // Clear the engine's derived state for this lineage
                        // member by exact key (BM25 postings + Drawer-keyed
                        // vectors). Each lineage member's canonical text
                        // lives only in its own Drawer row — no second copy.
                        c.remove_content(delete_id, now).map_err(|e| {
                            VerbDispatchError::Verb(VerbError::CrossKitVectorDeleteFailed {
                                row_id: delete_id.to_string(),
                                reason: e.to_string(),
                            })
                        })?;
                    }
                    if let Some(ref vs) = vector_store {
                        // Distillation lane scrub (GENIUSLOCUSKIT_SPEC § B-2a step 2):
                        // the distillation-features-v1 entry is
                        // keyed by the SOURCE drawer id. Each lineage member
                        // is a source drawer and may carry its own entry.
                        // UNCONDITIONAL on the corpus handle — the lane
                        // exists independently of the semantic embedding lane,
                        // and an orphaned structural fingerprint would leak a
                        // content-derived signature past the destruction
                        // contract. Runs BEFORE the corpus-model delete so the
                        // lane is scrubbed even when the corpus-less branch
                        // below would fail the semantic-lane delete.
                        vs.delete_all_vectors(
                            delete_id,
                            crate::brain::fingerprint_lane::DISTILLATION_LANE_MODEL_ID,
                        )
                        .map_err(|e| {
                            VerbDispatchError::Verb(VerbError::CrossKitVectorDeleteFailed {
                                row_id: delete_id.to_string(),
                                reason: format!("{:?}", e),
                            })
                        })?;
                        // SECURITY: encoder-lane scrub (destruction contract,
                        // GENIUSLOCUSKIT_SPEC §B-2a step 2). The span-encode
                        // duty stores up to max_spans int8 span vectors per
                        // drawer under the ENCODER's model id
                        // (`<model>-w<window>`), which is neither the
                        // distillation lane nor the corpus model id, so the
                        // two deletes around this one never touch them.
                        // Every registered encoder model id is scrubbed so no
                        // content-derived span embedding, dequantisation
                        // scale, word bound or content-version fingerprint
                        // outlives the erase. Same fail-closed block: a
                        // failure seals the orphan audit, never a success.
                        self.scrub_encoder_lanes(handle, vs, delete_id)
                            .map_err(VerbDispatchError::Verb)?;
                        if let Some(ref c) = corpus {
                            // For .glk estates the registered VectorStore IS
                            // the corpus's shared store (one store, one
                            // resident array), so deleting its vectors for
                            // this row also invalidates the resident slot
                            // that findNearest reads. The delete is keyed by
                            // (row, model), so derive modelID from the corpus.
                            let model_id = c.model_id();
                            vs.delete_all_vectors(delete_id, &model_id).map_err(|e| {
                                VerbDispatchError::Verb(VerbError::CrossKitVectorDeleteFailed {
                                    row_id: delete_id.to_string(),
                                    reason: format!("{:?}", e),
                                })
                            })?;
                        } else {
                            // Standalone VectorStore registered without a
                            // Corpus (not a standard provisioning path, but
                            // handled defensively). The modelID is not
                            // available; raise a clear error rather than
                            // silently leaving an orphan.
                            return Err(VerbDispatchError::Verb(
                                VerbError::CrossKitVectorDeleteFailed {
                                    row_id: row_id.to_string(),
                                    reason: format!(
                                        "standalone VectorStore registered without a Corpus — \
                                         model_id unavailable for delete_all_vectors; \
                                         manual cleanup required for estate {}",
                                        uuid_to_str(&handle.estate_uuid)
                                    ),
                                },
                            ));
                        }
                    }
                }
                Ok(())
            })();

            if let Err(step2_err) = step2_result {
                // Step 2 failed. Seal an "expungeOrphan" audit to record the
                // partial state honestly: row is tombstoned+scrubbed but the
                // vector embedding was NOT removed (§B-2a fail path).
                //
                // The orphan-seal result is NOT discarded. If the seal also
                // fails (double-failure: step-2 delete failed AND the audit
                // cannot record the orphan state), the seal error is folded
                // into the returned error's reason string so the ARIA caller
                // surfaces both failures. The row remains detectable by the
                // `run_expunge_integrity_sweep` maintenance pass, which
                // queries for tombstoned rows without a tombstone/expungeOrphan
                // audit event and re-attempts remediation.
                //
                // The seal error is folded into the reason string (library kits
                // have no OS logger), and step2_err is returned as the principal cause.
                let step2_err = match estate.seal_expunge_orphan_audit(row_id, &unsealed_event, now) {
                    Ok(()) => step2_err,
                    Err(seal_err) => {
                        // Double-failure: fold the seal error into the
                        // CrossKitVectorDeleteFailed reason so callers learn
                        // both the delete failure and the audit failure from
                        // the single returned error.
                        match step2_err {
                            VerbDispatchError::Verb(VerbError::CrossKitVectorDeleteFailed {
                                ref row_id,
                                ref reason,
                            }) => VerbDispatchError::Verb(VerbError::CrossKitVectorDeleteFailed {
                                row_id: row_id.clone(),
                                reason: format!(
                                    "{}; orphan-audit seal also failed: {}",
                                    reason,
                                    seal_err
                                ),
                            }),
                            other => other,
                        }
                    }
                };
                return Err(step2_err);
            }
        }

        // Step 2.5 — Dataset table cascade.
        //
        // When the erased drawer is a dataset handle (ContentKind::Dataset),
        // drop the backing dataset table and append a supplementary
        // "datasetTableDrop" audit event. Both the handle erase (sealed in
        // step 3 as "tombstone") and the table drop land in the audit log for
        // the same drawer row so the full erase is auditable.
        //
        // Semantics:
        //   - `drop_dataset` uses DROP TABLE IF EXISTS — a missing table is a
        //     no-op, not an error.
        //   - A `DatasetStore` may not be available on all backends; if
        //     `dataset_store()` errors the cascade is skipped silently.
        //   - Cascade failures (non-featureGated errors) propagate so callers
        //     learn of partial erase. Step 3 is NOT reached on cascade failure.
        if let Some(dataset_id) = dataset_id_to_erase {
            if let Some(storage) = self.storages.get(handle).cloned() {
                if let Ok(ds) = storage.dataset_store() {
                    ds.drop_dataset(dataset_id).map_err(|e| {
                        VerbDispatchError::Verb(VerbError::CrossKitVectorDeleteFailed {
                            row_id: row_id.to_string(),
                            reason: format!(
                                "dataset table drop failed for dataset_id {}: {}",
                                dataset_id, e
                            ),
                        })
                    })?;
                    // Append a supplementary audit event recording the table drop.
                    // `append_supplementary_audit` computes the SHA-256 content-ID
                    // internally (substrate_lib is a LocusKit dep, not a GLK dep —
                    // so AuditEvent construction stays in the LocusKit layer).
                    //
                    // Audit append failure after a successful table drop:
                    // log but do NOT abort — proceed to step 3 so the
                    // tombstone audit still seals.
                    if let Err(e) = estate.append_supplementary_audit(
                        &unsealed_event,
                        "datasetTableDrop",
                        &format!("dataset table dropped on handle erase: {}", dataset_id),
                    ) {
                        eprintln!(
                            "[glk-expunge] datasetTableDrop audit append failed dataset_id={} error={:?}",
                            dataset_id, e
                        );
                    }
                }
            }
        }

        // Step 3 — Seal success audit. Both storage and cross-kit delete
        // succeeded for every gate-admitted member; the audit records what
        // was actually erased. Refused siblings were never scrubbed, never
        // vector-deleted, and never ledgered — the returned outcome is the
        // caller's only honest summary (SPEC B-8b).
        estate
            .seal_expunge_audit(&unsealed_event)
            .map_err(|e| remap("expunge", &uuid_to_str(&handle.estate_uuid), e))?;

        let tombstoned_count = scrubbed_ids.len();
        Ok(ExpungeVerbOutcome {
            refused_sibling_ids,
            skipped_above_unlock,
            skipped_not_exportable,
            tombstoned_count,
        })
    }
}
