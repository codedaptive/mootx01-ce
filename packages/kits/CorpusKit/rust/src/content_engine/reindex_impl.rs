// One function of 308 lines; it stays whole under the small-files conversion's no-logic-change rule.

use super::*;

impl CorpusContentEngine {
    /// The pass behind every reindex entry point. `owned` is the building shadows
    /// the caller found for the pass's models: each of those models resumes its open
    /// shadow instead of beginning one (SPEC B-30). Training stages the new basis
    /// rows; the publish commits them in the same transaction that flips the
    /// trainable generations, so a reindex never persists a basis apart from
    /// its generation. An exit that does not reach the publish commit (an
    /// error in the span, a budget stop, a refused publish) ends every shadow this
    /// pass began or resumed and restores the serving bases in memory
    /// (`end_unpublished_reindex`). A pass that returns before the span leaves the
    /// owned shadows to `settle_owned_shadows`.
    ///
    /// `bounded_ids` is the set a budget admitted: training reads it and, with
    /// no `reembed_ids`, the re-embed walks it. `reembed_ids` replaces only the
    /// re-embed set (the young-basis settle passes the indexed IDs, so a record
    /// the source no longer holds has its derived state cleared); training
    /// still reads `bounded_ids`, or the source's active IDs.
    ///
    /// `only_models` (the young-basis settle's young, grown models) restricts
    /// the pass to those trainable models: only they train, shadow and publish,
    /// and the other trainable models keep their basis and serving generation.
    /// A record whose checkpoint is current skips each other trainable model
    /// whose coverage row for it holds that model's current basis digest
    /// (`settle_record_filter`); every other slot, for that record and for a
    /// record behind its source, is written, the other trainable models with
    /// their serving basis into their serving generation. `None` takes every
    /// trainable model. `abandoned` names the models whose building shadow the
    /// settle abandoned before the pass: their coverage is not read, so every
    /// record is written for them.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn reindex_impl(
        &self,
        now_millis: i64,
        budget: Option<&RetrainingBudget>,
        bounded_ids: Option<Vec<CorpusContentId>>,
        progress: Option<&dyn Fn(&crate::CorpusRetrainingProgress)>,
        owned: &[String],
        reembed_ids: Option<Vec<CorpusContentId>>,
        only_models: Option<&[String]>,
        abandoned: &[String],
    ) -> CorpusKitResult<crate::CorpusRetrainingReport> {
        // Identify trainable model IDs: slots whose fresh_basis_blob is Some
        // (RandomIndexing, LSA), within `only_models`. Their new vectors will be
        // written into a shadow generation and published atomically. Non-trainable
        // (Deterministic/stateless) slots are not swapped.
        let trainable_model_ids: Vec<String> = self
            .slots
            .iter()
            .filter(|slot| slot.fresh_basis_blob.is_some())
            .map(|slot| slot.model_id.clone())
            .filter(|model_id| only_models.map_or(true, |only| only.contains(model_id)))
            .collect();

        // Training installs each new basis in memory at once, while the vectors
        // still serving were built under the one it displaces. `staged` keeps
        // every displaced serving provider and digest, on every pass, so an exit
        // that does not publish puts them back. No basis row is persisted before
        // the publish, so none needs undoing: the new basis rows are committed
        // only by the publish. Training does commit the counts and references;
        // they are source-derived training state, do not serve queries, and are
        // not restored.
        let mut staged = StagedBases::default();
        if !trainable_model_ids.is_empty() {
            Self::check_retraining_budget(budget)?;
        }

        // Progress: the model ids under retrain, and the document total the
        // re-embed pass will walk (the re-embed set when the caller gave one, else
        // the bounded set when a budget admitted one). Read before any shadow is
        // begun or resumed, so a failure here leaves no shadow of this pass to end.
        let progress_model_id = trainable_model_ids.join(",");
        let progress_total = match reembed_ids.as_ref().or(bounded_ids.as_ref()) {
            Some(ids) => ids.len(),
            None => self.source.active_content_ids()?.len(),
        };
        let report_progress = |phase: crate::RetrainingPhase, done: usize| {
            if let Some(progress) = progress {
                progress(&crate::CorpusRetrainingProgress {
                    phase, model_id: progress_model_id.clone(), done, total: progress_total,
                });
            }
        };

        // Shadow generations for the pass's trainable models (SPEC B-30). An owned
        // model resumes the shadow G that a stopped pass left open: begin would end G
        // and allocate G + 1, so it is skipped for that model. Every other
        // trainable model of the pass begins a shadow BEFORE training. The VectorStore routes
        // all subsequent add_payloads calls for these models to their shadow
        // generation automatically, and index_whole_content_batch does not need to
        // know which models are shadow-active. Non-trainable model writes land on
        // the serving generation unchanged (their resident structures continue
        // serving throughout the build), and so do a trainable model's outside
        // `only_models`, written only for a record behind its source, one its
        // coverage at the model's current digest does not hold, or any record when
        // the settle abandoned the model's shadow.
        let resumed: Vec<String> = trainable_model_ids
            .iter()
            .filter(|model_id| owned.contains(model_id))
            .cloned()
            .collect();
        let begun: Vec<String> = trainable_model_ids
            .iter()
            .filter(|model_id| !owned.contains(model_id))
            .cloned()
            .collect();
        // The generation each trainable model's publish must still find building:
        // the one a resumed model's stopped pass left, or the one begun here.
        let mut generations: HashMap<String, i64> = if resumed.is_empty() {
            HashMap::new()
        } else {
            self.vector_store
                .building_shadow_generations()
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?
                .into_iter()
                .filter(|(model_id, _)| resumed.contains(model_id))
                .collect()
        };
        if !begun.is_empty() {
            let refs: Vec<&str> = begun.iter().map(|s| s.as_str()).collect();
            match self.vector_store.begin_shadow_generation(&refs) {
                Ok(begun_generations) => generations.extend(begun_generations),
                Err(error) => {
                    // A begin that fails part way may have opened some of these shadows.
                    let _ = self.vector_store.abandon_shadow_generation(&refs);
                    return Err(CorpusKitError::StoreUnavailable(format!("{error:?}")));
                }
            }
        }

        // The span between the shadow begin or resume and the publish: resume,
        // training (which stages the basis rows) and the re-embed. The
        // immediately-invoked closure keeps `?` from propagating past it, so every
        // error reaches `end_unpublished_reindex`, which abandons the shadows and
        // restores the serving bases. No vectors are then left at a shadow
        // generation that will never become visible (the third state the
        // governing invariant forbids).
        //
        // Deferred-index bracket: begin_deferred_index / publish_resident_index track
        // in-memory resident index updates only; storage writes for non-trainable
        // models are committed as they occur. A mid-reindex failure leaves the
        // in-memory binary lane stale but storage consistent — the next successful
        // reindex's publish_resident_index corrects it. No "cancel_deferred_index"
        // call exists or is needed; the stale state is transient and self-correcting.
        let span_result: CorpusKitResult<()> = (|| {
            // Resume each owned shadow: empty G of the rows the stopped pass left, so
            // the re-embed below writes a complete generation and no row of the dead
            // attempt is served. It runs inside the span, so a failure abandons G.
            for model_id in &resumed {
                self.vector_store
                    .replace_model_vectors(model_id, &[])
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
            }
            // Force training of the pass's trainable slots. Routing may restore from
            // counts or train from the corpus; the re-embed pass uses the newly
            // installed bases, whose rows are staged for the publish. No vector rows
            // are written here.
            report_progress(crate::RetrainingPhase::Training, 0);
            self.train_trainable_slots_impl(
                now_millis, true, budget, bounded_ids.clone(), Some(&mut staged), only_models)?;
            // A settle's per-record filter reads each unselected model's
            // coverage once for the pass; those models do not train in it.
            let settle = only_models.map(|only| self.settle_scope(only, abandoned)).transpose()?;

            // Bulk-write bracket for non-trainable model writes (stateless slots):
            // defers resident dense-index updates for the O(corpus) pass and publishes
            // once at the end. Trainable-model writes bypass resident structures by
            // VectorStore shadow-write contract (shadow rows never enter the binary
            // lane, float indices, or HNSW structures during the build phase).
            self.vector_store
                .begin_deferred_index()
                .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?;
            let ids = match reembed_ids.as_ref().or(bounded_ids.as_ref()) {
                Some(ids) => ids.clone(),
                None => self.source.active_content_ids()?,
            };
            if matches!(
                self.configuration.index_unit(),
                CorpusIndexUnitPolicy::WholeContent
            ) {
                // Bound both worker admission and prepared-result memory. Worker
                // joins preserve slice/input order; all durable writes remain on
                // this caller thread in BM25 -> vectors -> coverage -> checkpoint
                // order.
                //
                // Bulk re-embed: the ids are walked in large chunks
                // (`reembed_chunk_size`, which bounds one chunk's prepared-result
                // memory). Each chunk is embedded across all cores and then
                // written `WRITE_TRANSACTION_RECORDS` records per storage
                // transaction (BM25 postings, vectors, coverage, checkpoints), in
                // input order, so a record's checkpoint advances only together
                // with its postings and vectors. The pass runs inside the
                // storage's bulk-write bracket: the log is checkpointed once per
                // `BULK_WRITE_WAL_PAGES` and restarted, so it never grows with the
                // whole pass, and is truncated when the pass ends, instead of
                // every commit paying a checkpoint and its fsync.
                // The estate is rebuilding for the whole pass and makes no
                // serving promise; the pass's trainable models' rows go to the shadow
                // generation and only the publish below makes them visible.
                let chunk_size = self.reembed_chunk_size.load(Ordering::Relaxed);
                // The bracket speaks `StorageError`; the pass's own error (a
                // budget stop is a distinct variant callers match on) is kept
                // here and returned unchanged.
                let mut pass_error: Option<CorpusKitError> = None;
                let pass = self.storage.with_bulk_writes(&mut || {
                    let mut done = 0usize;
                    for batch in ids.chunks(chunk_size) {
                        let step = Self::check_retraining_budget(budget).and_then(|()| {
                            self.index_whole_content_batch(batch, now_millis, SlotScope::All, true, settle.as_ref())
                        });
                        if let Err(error) = step {
                            let marker = persistence_kit::StorageError::BackendError {
                                underlying: format!("{error:?}"),
                            };
                            pass_error = Some(error);
                            return Err(marker);
                        }
                        done += batch.len();
                        report_progress(crate::RetrainingPhase::ReEmbedding, done);
                    }
                    Ok(())
                });
                if let Some(error) = pass_error {
                    return Err(error);
                }
                pass.map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
            } else {
                // Standalone passage policies also replace durable range rows;
                // keep that mutation path serialized and policy-bound.
                let mut done = 0usize;
                for id in ids {
                    Self::check_retraining_budget(budget)?;
                    match self.source.record(&id)? {
                        Some(record) => {
                            if let Some(checkpoint) = self.prepare_index_record(
                                &record,
                                None,
                                true,
                                now_millis,
                                SlotScope::All,
                                None,
                                settle.as_ref(),
                                true,
                            )? {
                                self.index_state.advance(&checkpoint)?;
                            }
                        }
                        None => self.clear_derived_state(&id, now_millis)?,
                    }
                    done += 1;
                    if done % 500 == 0 {
                        report_progress(crate::RetrainingPhase::ReEmbedding, done);
                    }
                }
            }

            Self::check_retraining_budget(budget)?;
            Ok(())
        })();
        if let Err(error) = span_result {
            return self.end_unpublished_reindex(&trainable_model_ids, staged, error);
        }

        // Atomic publish for trainable models: one shadow mutation transaction
        // checks each model's shadow is still the building generation this pass
        // owns, moves its `vector_generations` entry from serving_generation to
        // shadow_generation (shadow_state 'pending-reclaim' for the old one), and
        // writes the staged basis rows. A reader, or a reopen, sees the old basis
        // with the old vectors or the new basis with the new vectors, never a
        // mixture. A refused or failed publish is an unpublished exit. Deleting
        // the old generation's rows is a separate duty (idempotent, resumable,
        // not called here).
        #[cfg(feature = "test-seams")]
        if self.reindex_publish_seams() {
            return Ok(crate::CorpusRetrainingReport {
                completed_model_ids: Vec::new(),
                skipped_model_ids: BTreeMap::new(),
            });
        }
        if !trainable_model_ids.is_empty() {
            report_progress(crate::RetrainingPhase::Publishing, progress_total);
            if let Err(error) = self.publish_bases_with_generation(&trainable_model_ids, &generations, &staged) {
                return self.end_unpublished_reindex(&trainable_model_ids, staged, error);
            }
        }

        // Past the commit point a failure returns its error without restoring
        // or abandoning anything: the new bases and generations are published.
        // The deferred resident index (the binary lane: MIH + brute-force) gets
        // its one bulk rebuild here, over the non-trainable writes and the
        // published generations; then each published model's HNSW graph is
        // rebuilt from its new serving rows.
        self.vector_store
            .publish_resident_index()
            .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?;
        for model_id in &trainable_model_ids {
            self.vector_store
                .rebuild_hnsw_index(model_id)
                .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?;
        }

        self.provider_configuration_store
            .mark_current(&self.provider_generation_token(), now_millis)?;
        let mut completed_model_ids = trainable_model_ids;
        completed_model_ids.sort();
        Ok(crate::CorpusRetrainingReport {
            completed_model_ids,
            skipped_model_ids: BTreeMap::new(),
        })
    }
}
