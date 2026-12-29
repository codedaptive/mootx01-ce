// One function of 287 lines; it stays whole under the small-files conversion's no-logic-change rule.

use super::*;

impl CorpusContentEngine {
    /// Shared whole-content compute-parallel/write-serial kernel. Migration
    /// selects stateless slots and honors existing checkpoints; full reindex
    /// selects every published slot and forces replacement after retraining;
    /// a settle's pass (`settle`) skips, for each record whose checkpoint is
    /// current, the unselected trainable slots `settle_record_filter` names.
    /// Passage-range replacement remains on `prepare_index_record` because it
    /// also mutates database-bound range rows.
    pub(super) fn index_whole_content_batch(
        &self,
        ids: &[String],
        now_millis: i64,
        slot_scope: SlotScope,
        force: bool,
        settle: Option<&settle_record_filter::SettleScope>,
    ) -> CorpusKitResult<usize> {
        if ids.is_empty() {
            return Ok(0);
        }
        if !matches!(
            self.configuration.index_unit(),
            CorpusIndexUnitPolicy::WholeContent
        ) {
            return Err(CorpusKitError::InvalidConfiguration(
                "whole-content batch indexing requires the wholeContent index unit".into(),
            ));
        }
        let claimed = self.register_desired_claims(now_millis)?;

        // The batch's records are read in one source call, one indexed query per
        // chunk of ids, so the whole retrain does not issue a query per record.
        // The map holds exactly the records `record` answers per id.
        let id_refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let resolved = self.source.records_for(&id_refs)?;
        let states = match force && settle.is_none() {
            true => HashMap::new(),
            false => self.index_state.states_for(ids)?,
        };
        // A settle's filtered records, with the unselected models each skips.
        let mut skipped: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut records = Vec::with_capacity(ids.len());
        for id in ids {
            Self::validate(id)?;
            let Some(record) = resolved.get(id).cloned() else {
                self.clear_derived_state(id, now_millis)?;
                continue;
            };
            let current = states.get(id).filter(|existing| Self::checkpoint_is_current(existing, &record));
            if current.is_some() && !force {
                continue;
            }
            let record_skipped = settle_record_filter::settle_record_filter(settle, current.is_some(), id);
            if !record_skipped.is_empty() {
                skipped.insert(id, record_skipped);
            }
            records.push(record);
        }
        if records.is_empty() {
            return Ok(0);
        }

        let selected: Vec<usize> = self
            .slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| {
                if slot_scope == SlotScope::StatelessOnly && slot.fresh_basis_blob.is_some() {
                    return None;
                }
                if slot.fresh_basis_blob.is_some() && slot.basis_digest.lock().unwrap().is_empty() {
                    return None;
                }
                Some(index)
            })
            .collect();
        let guards: Vec<_> = selected
            .iter()
            .map(|index| {
                self.slots[*index]
                    .handle
                    .lock()
                    .map_err(|_| CorpusKitError::StoreUnavailable("provider lock poisoned".into()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let providers: Vec<&dyn synapsekit::EmbeddingProvider> =
            guards.iter().map(|guard| guard.provider()).collect();
        // (model id, model version, basis digest, writes lane 0, writes lane 1).
        let metadata: Vec<(String, String, String, bool, bool)> = selected
            .iter()
            .zip(providers.iter())
            .map(|(index, provider)| {
                (
                    provider.model_id().to_string(),
                    provider.model_version().to_string(),
                    self.slots[*index].basis_digest.lock().unwrap().clone(),
                    *index == 0 || self.configuration.mode() == CorpusOperatingMode::Standalone,
                    claimed.contains(&VectorRepresentationKey::new(
                        provider.model_id(),
                        provider.model_version(),
                        1,
                    )),
                )
            })
            .collect();
        let cap = self.embed_concurrency_cap();
        let embed_started = std::time::Instant::now();
        let slice_len = ((records.len() + cap - 1) / cap).max(1);
        let providers_ref = &providers;
        let metadata_ref = &metadata;
        let skipped_ref = &skipped;
        let prepared: Vec<(
            CorpusContentRecord,
            Vec<String>,
            Vec<VectorPayloadInput>,
            Vec<(String, String, String)>,
        )> = std::thread::scope(|scope| -> CorpusKitResult<Vec<_>> {
            let handles: Vec<_> = records
                .chunks(slice_len)
                .map(|slice| {
                    scope.spawn(move || -> CorpusKitResult<Vec<_>> {
                        let mut output = Vec::with_capacity(slice.len());
                        for record in slice {
                            let mut rows = Vec::with_capacity(providers_ref.len() * 2);
                            let mut covered = Vec::with_capacity(providers_ref.len());
                            let record_skipped = skipped_ref.get(record.id.as_str());
                            for (provider, meta) in providers_ref.iter().zip(metadata_ref.iter()) {
                                if record_skipped.is_some_and(|models| models.contains(&meta.0.as_str())) {
                                    continue;
                                }
                                // Float-lane embedding uses effective_dense_text so the dense-
                                // composition text (when present) is used for the vector while
                                // BM25 below uses the lexical text unchanged.
                                let (engram, floats) =
                                    provider.embed_pair(record.effective_dense_text()).map_err(|error| {
                                        CorpusKitError::EmbeddingFailed(format!("{error:?}"))
                                    })?;
                                // The engram row when this slot writes lane 0; the pooled float
                                // row only while the claim set holds the slot's lane-1 key.
                                if meta.3 {
                                    rows.push(VectorPayloadInput {
                                        item_id: record.id.clone(),
                                        vector_index: 0,
                                        payload: VectorPayload::from_engram(&engram),
                                        model_id: meta.0.clone(),
                                        model_version: meta.1.clone(),
                                        // The record's filed date, never the write instant.
                                        filed_at_ms: record.filed_at_millis,
                                    });
                                }
                                {
                                    if meta.4 && !floats.is_empty() {
                                        rows.push(VectorPayloadInput {
                                            item_id: record.id.clone(),
                                            vector_index: 1,
                                            payload: RIRepresentation::storage_payload(&floats, &meta.0)
                                                .map_err(|error| CorpusKitError::EmbeddingFailed(format!("{error:?}")))?,
                                            model_id: meta.0.clone(),
                                            model_version: meta.1.clone(),
                                            filed_at_ms: record.filed_at_millis,
                                        });
                                    }
                                }
                                covered.push((record.id.clone(), meta.0.clone(), meta.2.clone()));
                            }
                            output.push((
                                record.clone(),
                                // BM25 tokenisation always uses the lexical
                                // text: the verbatim text plus the ssc_facts
                                // supplement, exactly as the per-record path
                                // (`replace_units`) and the drain compose it.
                                default_keyword_tokens(&lexical_index_text(record)),
                                rows,
                                covered,
                            ));
                        }
                        Ok(output)
                    })
                })
                .collect();
            let mut output = Vec::with_capacity(records.len());
            for handle in handles {
                output.extend(handle.join().expect("structural worker panicked")?);
            }
            Ok(output)
        })?;
        drop(guards);
        self.batch_embed_nanos
            .fetch_add(embed_started.elapsed().as_nanos() as u64, Ordering::Relaxed);
        let write_started = std::time::Instant::now();

        // The batch is written WRITE_TRANSACTION_RECORDS records at a time, each slice as one
        // storage transaction carrying its BM25 postings, vectors, coverage and checkpoints. A re-embed chunk is
        // 20,000 records (`DEFAULT_REEMBED_CHUNK_SIZE`, sized for the parallel embed), and one
        // transaction of all of it put hundreds of MB in the WAL that no checkpoint can fold
        // until it commits; a slice keeps each commit well under the bulk bound
        // (`persistence_kit::sqlite::BULK_WRITE_WAL_PAGES`). A drain batch is smaller than a slice
        // and still commits once.
        let generation = self.current_basis_generation.load(Ordering::Acquire);
        let vector_store = &self.vector_store;
        let coverage_store = &self.coverage_store;
        let index_state = &self.index_state;
        let inverted_index = &self.inverted_index;
        for slice in prepared.chunks(WRITE_TRANSACTION_RECORDS) {
            // ONE storage transaction carries the slice's BM25 postings, vector rows,
            // coverage rows, and index-state checkpoints, in that order. The postings
            // delete each record's old rows, then insert one row per distinct TERM plus
            // its length row (`InvertedIndexStore::index_into`). Committed one row at a
            // time, those writes would make SQLite's WAL autocheckpoint fsync every ~1000
            // frames. Every write goes through the estate storage, whose coordinator makes
            // the estate's other writers wait for the commit. The transaction makes a
            // crash resumable: a record's checkpoint (and its coverage row, which names
            // the basis digest its vectors were computed under) becomes visible only
            // together with that record's postings and vectors, so a record the pass had
            // not finished keeps its old checkpoint and coverage and is redone on the next
            // pass. It also keeps the pass cheap: one commit per slice, not a
            // fsync-bearing commit per row.
            let rows: Vec<_> = slice
                .iter()
                .flat_map(|item| item.2.iter().cloned())
                .collect();
            let covered: Vec<_> = slice
                .iter()
                .flat_map(|item| item.3.iter().cloned())
                .collect();
            let checkpoints: Vec<CorpusIndexState> = slice
                .iter()
                .map(|(record, _, _, record_covered)| {
                    // Build the operational bitmap for this checkpoint: lexically_indexed=1,
                    // has_dense_text from the record, coverage bits for each registered provider
                    // in `record_covered` and each model a settle skipped (its coverage row
                    // holds the current digest), generation stamp.
                    let mut bitmap = fresh_checkpoint_bitmap();
                    if record.dense_composition_text.is_some() {
                        bitmap |= INDEX_BIT_HAS_DENSE_TEXT;
                    }
                    let record_skipped = skipped.get(record.id.as_str()).into_iter().flatten().copied();
                    for model_id in record_covered.iter().map(|(_, model_id, _)| model_id.as_str()).chain(record_skipped) {
                        if let Some(k) = coverage_mask_bit_offset(model_id) {
                            bitmap = setting_coverage_slot(bitmap, k, generation);
                        }
                    }
                    CorpusIndexState {
                        content_id: record.id.clone(),
                        revision: record.revision,
                        digest: record.digest.clone(),
                        index_version: CONTENT_ENGINE_INDEX_VERSION,
                        applied_cursor: None,
                        updated_at_millis: now_millis,
                        operational_bitmap: bitmap,
                    }
                })
                .collect();
            let mut changes = Vec::with_capacity(slice.len());
            inverted_index.begin_writes();
            let slice_written = self.storage
                .transaction(persistence_kit::IsolationLevel::Serializable, &mut |txn| {
                    changes.clear();
                    let row_store = txn.row_store();
                    let to_storage = |what: &str, error: String| {
                        persistence_kit::StorageError::BackendError {
                            underlying: format!("{what}: {error}"),
                        }
                    };
                    for (record, tokens, _, _) in slice {
                        changes.push(inverted_index.index_into(&record.id, tokens, row_store.as_ref())?);
                    }
                    if !rows.is_empty() {
                        vector_store
                            .add_payloads_into(&rows, &row_store)
                            .map_err(|e| to_storage("batch vectors", format!("{e:?}")))?;
                    }
                    coverage_store
                        .mark_covered_into(&covered, now_millis, &row_store)
                        .map_err(|e| to_storage("batch coverage", format!("{e:?}")))?;
                    for checkpoint in &checkpoints {
                        index_state
                            .advance_into(checkpoint, &row_store)
                            .map_err(|e| to_storage("batch checkpoint", format!("{e:?}")))?;
                    }
                    Ok(())
                })
                .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")));
            slice_written.inspect_err(|_| inverted_index.abandon_writes())?;
            inverted_index.commit_writes(&changes);
        }
        self.batch_write_nanos
            .fetch_add(write_started.elapsed().as_nanos() as u64, Ordering::Relaxed);
        Ok(prepared.len())
    }
}
