// One function of 203 lines; it stays whole under the small-files conversion's no-logic-change rule.

use super::*;

impl CorpusContentEngine {
    /// Produce every derived row and the final checkpoint, but leave the
    /// checkpoint uncommitted. The durable queue uses this seam to atomically
    /// publish batch-maintained counts with all corresponding checkpoints.
    /// `settle` (a settle's pass) skips, for a record whose checkpoint is
    /// current, the unselected trainable slots `settle_record_filter` names,
    /// and limits first-ingest training to its models; `pass_held` says the
    /// caller holds the reindex pass gate.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare_index_record(
        &self,
        record: &CorpusContentRecord,
        applied_cursor: Option<&str>,
        force: bool,
        now_millis: i64,
        slot_scope: SlotScope,
        deferred: Option<&mut DrainWrites>,
        settle: Option<&settle_record_filter::SettleScope>,
        pass_held: bool,
    ) -> CorpusKitResult<Option<CorpusIndexState>> {
        // Idempotence anchor: a checkpoint covering this exact (revision,
        // digest, index_version) means the derived rows are complete —
        // replay writes NOTHING. `force` (reindex) bypasses deliberately, and
        // reads the checkpoint only for a settle's filter. Under a drain batch
        // the checkpoint was read with the whole batch (`DrainWrites::index_states`).
        let live;
        let existing = match deferred.as_deref().and_then(|d| d.index_states.get(&record.id)) {
            Some(known) => known.as_ref(),
            None if !force || settle.is_some() => {
                live = self.index_state.state(&record.id)?;
                live.as_ref()
            }
            None => None,
        };
        let current = existing.filter(|existing| Self::checkpoint_is_current(existing, record));
        if current.is_some() && !force {
            return Ok(None);
        }
        let skipped = settle_record_filter::settle_record_filter(settle, current.is_some(), &record.id);
        // A drain registers once at its batch instant before preparing jobs
        // and carries that set in `DrainWrites::claimed`; do not refresh those
        // claims with a per-job checkpoint instant. Direct indexing and passage
        // reindexing have no drain context and claim here. Read before the
        // filter below drops the drain context for passages.
        let claimed = match deferred.as_deref() {
            Some(parked) => parked.claimed.clone(),
            None => self.register_desired_claims(now_millis)?,
        };
        if slot_scope == SlotScope::All {
            self.first_ingest_train_if_needed(now_millis, pass_held, settle.map(|scope| scope.only))?;
        }

        let units = self.replace_units(record)?;

        // Coverage is a write about the batch, not the job: under a drain it
        // takes the batch instant (Swift `drainIndexBatch` stamps its coverage
        // with `batchNow`), with or without parking. Direct indexing and
        // reindexing have no drain and stamp their own `now_millis`. Read
        // before the filter below drops the drain context for passages.
        let coverage_now_millis =
            deferred.as_deref().map_or(now_millis, |parked| parked.batch_now_millis);

        // Deferral is for whole-content units only: passage policies replace
        // and delete durable derived rows per record, and that order must
        // not interleave with writes parked for the batch flush. A passage
        // record under a drain therefore writes its postings, vector rows and
        // coverage immediately below, the coverage at the batch instant.
        let mut deferred = deferred.filter(|_| {
            matches!(
                self.configuration.index_unit(),
                CorpusIndexUnitPolicy::WholeContent
            )
        });

        // BM25 indexing always uses the lexical text (second tuple element),
        // regardless of whether a dense-composition text is present. Under a
        // drain batch the postings are parked and written by
        // `flush_drain_writes` in one transaction.
        for (key, text, _dense) in &units {
            let tokens = default_keyword_tokens(text);
            match deferred.as_deref_mut() {
                Some(parked) => parked.keywords.push((record.id.clone(), key.clone(), tokens)),
                None => self
                    .inverted_index
                    .index(key, &tokens)
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?,
            }
        }

        // Attached mode writes the binary (Hamming) row for the DEFAULT
        // slot only: every GLK binary reader probes the default model;
        // non-default binary rows would be unreachable weight. Standalone
        // keeps per-slot binary lanes.
        let mut rows: Vec<VectorPayloadInput> =
            Vec::with_capacity(units.len() * self.slots.len() * 2);
        let mut covered: Vec<(String, String, String)> = Vec::new();
        for (slot_index, slot) in self.slots.iter().enumerate() {
            if (slot_scope == SlotScope::StatelessOnly && slot.fresh_basis_blob.is_some())
                || skipped.contains(&slot.model_id.as_str())
            {
                continue;
            }
            let digest = slot.basis_digest.lock().unwrap().clone();
            // A trainable slot with no trained basis cannot embed; the
            // train + backfill phases cover it.
            if slot.fresh_basis_blob.is_some() && digest.is_empty() {
                continue;
            }
            let write_binary =
                slot_index == 0 || self.configuration.mode() == CorpusOperatingMode::Standalone;
            let handle = slot.handle.lock().unwrap();
            let provider = handle.provider();
            let write_float = claimed.contains(&VectorRepresentationKey::new(
                provider.model_id(),
                provider.model_version(),
                1,
            ));
            for (key, text, dense_composition_text) in &units {
                // Both vector lanes embed the unit's dense text: a whole-content
                // unit carries the record's effective_dense_text; a passage unit
                // carries None and embeds its lexical text, a verbatim sub-span.
                // BM25 uses only the lexical text — the lanes are kept separate.
                let embed_text = dense_composition_text.as_deref().unwrap_or(text);
                let (engram, floats) = provider
                    .embed_pair(embed_text)
                    .map_err(|e| CorpusKitError::EmbeddingFailed(format!("{e:?}")))?;
                // Two rows per unit and slot: the binary engram (vector_index 0)
                // when this slot writes the binary lane, and the pooled float
                // (vector_index 1) when the claim set holds the slot's lane-1 key
                // and the provider returns a non-empty one.
                if write_binary {
                    rows.push(VectorPayloadInput {
                        item_id: key.clone(),
                        vector_index: 0,
                        payload: VectorPayload::from_engram(&engram),
                        model_id: provider.model_id().to_string(),
                        model_version: provider.model_version().to_string(),
                        // The record's filed date, never the write instant.
                        filed_at_ms: record.filed_at_millis,
                    });
                }
                {
                    if write_float && !floats.is_empty() {
                        rows.push(VectorPayloadInput {
                            item_id: key.clone(),
                            vector_index: 1,
                            payload: RIRepresentation::storage_payload(&floats, provider.model_id())
                                .map_err(|error| CorpusKitError::EmbeddingFailed(format!("{error:?}")))?,
                            model_id: provider.model_id().to_string(),
                            model_version: provider.model_version().to_string(),
                            filed_at_ms: record.filed_at_millis,
                        });
                    }
                }
            }
            covered.push((record.id.clone(), provider.model_id().to_string(), digest));
        }
        // Coverage rows AFTER the vector rows are durable — coverage never
        // overstates the vectors table (and the checkpoint below never
        // overstates coverage). Under a drain batch of whole-content units
        // both are parked and `flush_drain_writes` keeps that order; otherwise
        // (direct indexing, reindexing, or a drained passage record) both are
        // written here, coverage at `coverage_now_millis`.
        match deferred.as_deref_mut() {
            Some(parked) => {
                parked.rows.extend(rows);
                parked.covered.extend(covered.iter().cloned());
            }
            None => {
                if !rows.is_empty() {
                    self.vector_store
                        .add_payloads(&rows)
                        .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
                }
                self.coverage_store.mark_covered(&covered, coverage_now_millis)?;
            }
        }

        // Build the operational bitmap for this checkpoint.
        // lexically_indexed=1 always; has_dense_text from the record;
        // coverage bits from the registered providers in `covered` and each
        // model a settle skipped (its coverage row holds the current digest).
        let generation = self.current_basis_generation.load(Ordering::Acquire);
        let mut bitmap = fresh_checkpoint_bitmap();
        if record.dense_composition_text.is_some() {
            bitmap |= INDEX_BIT_HAS_DENSE_TEXT;
        }
        for model_id in covered.iter().map(|(_, model_id, _)| model_id.as_str()).chain(skipped) {
            if let Some(k) = coverage_mask_bit_offset(model_id) {
                bitmap = setting_coverage_slot(bitmap, k, generation);
            }
        }

        // The caller publishes this checkpoint LAST.
        Ok(Some(CorpusIndexState {
            content_id: record.id.clone(),
            revision: record.revision,
            digest: record.digest.clone(),
            index_version: CONTENT_ENGINE_INDEX_VERSION,
            applied_cursor: applied_cursor.map(str::to_string),
            updated_at_millis: now_millis,
            operational_bitmap: bitmap,
        }))
    }
}
