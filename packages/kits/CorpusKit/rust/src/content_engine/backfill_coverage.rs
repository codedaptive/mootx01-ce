use super::*;

mod backfill_provider_coverage;

impl CorpusContentEngine {
    fn backfill_coverage(
        &self,
        now_millis: i64,
        batch_size: usize,
        targets: Vec<(usize, String, String)>,
    ) -> CorpusKitResult<usize> {
        let claimed = self.register_desired_claims(now_millis)?;

        let indexed: std::collections::HashSet<String> =
            self.indexed_content_ids()?.into_iter().collect();
        let mut missing_by_slot: std::collections::HashMap<
            usize,
            std::collections::HashSet<String>,
        > = std::collections::HashMap::new();
        for (index, model_id, digest) in &targets {
            let covered = self.coverage_store.covered_content_ids(model_id, digest)?;
            missing_by_slot.insert(*index, indexed.difference(&covered).cloned().collect());
        }
        let mut affected: Vec<String> = missing_by_slot
            .values()
            .flat_map(|set| set.iter().cloned())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        affected.sort();

        let guards: Vec<_> = targets
            .iter()
            .map(|(index, _, _)| {
                self.slots[*index]
                    .handle
                    .lock()
                    .map_err(|_| CorpusKitError::StoreUnavailable("provider lock poisoned".into()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let providers: Vec<&dyn EmbeddingProvider> =
            guards.iter().map(|guard| guard.provider()).collect();
        // (slot index, model id, model version, basis digest, writes lane 0,
        // writes lane 1).
        let metadata: Vec<(usize, String, String, String, bool, bool)> = targets
            .iter()
            .zip(providers.iter())
            .map(|((index, model_id, digest), provider)| {
                (
                    *index,
                    model_id.clone(),
                    provider.model_version().to_string(),
                    digest.clone(),
                    *index == 0 || self.configuration.mode() == CorpusOperatingMode::Standalone,
                    claimed.contains(&VectorRepresentationKey::new(
                        model_id.clone(),
                        provider.model_version(),
                        1,
                    )),
                )
            })
            .collect();
        let cap = self.embed_concurrency_cap();
        let mut written = 0usize;
        for (batch_index, chunk) in affected.chunks(batch_size.max(1)).enumerate() {
            let mut records = Vec::with_capacity(chunk.len());
            for id in chunk {
                if let Some(record) = self.source.record(id)? {
                    records.push(record);
                }
            }
            let slice_len = ((records.len() + cap - 1) / cap).max(1);
            let providers_ref = &providers;
            let metadata_ref = &metadata;
            let missing_ref = &missing_by_slot;
            let prepared: Vec<(Vec<VectorPayloadInput>, Vec<(String, String, String)>)> =
                std::thread::scope(|scope| -> CorpusKitResult<Vec<_>> {
                    let handles: Vec<_> = records
                        .chunks(slice_len)
                        .map(|slice| {
                            scope.spawn(move || -> CorpusKitResult<Vec<_>> {
                                let mut output = Vec::with_capacity(slice.len());
                                for record in slice {
                                    let mut rows = Vec::new();
                                    let mut covered = Vec::new();
                                    for (provider, meta) in
                                        providers_ref.iter().zip(metadata_ref.iter())
                                    {
                                        if !missing_ref
                                            .get(&meta.0)
                                            .map(|set| set.contains(&record.id))
                                            .unwrap_or(false)
                                        {
                                            continue;
                                        }
                                        // Float-lane embedding uses effective_dense_text,
                                        // same as prepare_index_record and the structural
                                        // batch embed path — recomposability contract.
                                        let (engram, floats) =
                                            provider.embed_pair(record.effective_dense_text()).map_err(|error| {
                                                CorpusKitError::EmbeddingFailed(format!(
                                                    "{error:?}"
                                                ))
                                            })?;
                                        // The engram row when this slot writes lane 0; the pooled
                                        // float row only while the claim set holds the slot's
                                        // lane-1 key.
                                        if meta.4 {
                                            rows.push(VectorPayloadInput {
                                                item_id: record.id.clone(),
                                                vector_index: 0,
                                                payload: VectorPayload::from_engram(&engram),
                                                model_id: meta.1.clone(),
                                                model_version: meta.2.clone(),
                                                // The record's filed date, never the backfill instant.
                                                filed_at_ms: record.filed_at_millis,
                                            });
                                        }
                                        {
                                            if meta.5 && !floats.is_empty() {
                                                rows.push(VectorPayloadInput {
                                                    item_id: record.id.clone(),
                                                    vector_index: 1,
                                                    payload: RIRepresentation::storage_payload(&floats, &meta.1)
                                                        .map_err(|error| CorpusKitError::EmbeddingFailed(format!("{error:?}")))?,
                                                    model_id: meta.1.clone(),
                                                    model_version: meta.2.clone(),
                                                    filed_at_ms: record.filed_at_millis,
                                                });
                                            }
                                        }
                                        covered.push((
                                            record.id.clone(),
                                            meta.1.clone(),
                                            meta.3.clone(),
                                        ));
                                    }
                                    output.push((rows, covered));
                                }
                                Ok(output)
                            })
                        })
                        .collect();
                    let mut output = Vec::with_capacity(records.len());
                    for handle in handles {
                        output.extend(handle.join().expect("coverage worker panicked")?);
                    }
                    Ok(output)
                })?;
            let rows: Vec<_> = prepared
                .iter()
                .flat_map(|item| item.0.iter().cloned())
                .collect();
            let covered: Vec<_> = prepared
                .iter()
                .flat_map(|item| item.1.iter().cloned())
                .collect();
            if !rows.is_empty() {
                self.vector_store
                    .add_payloads(&rows)
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
            }
            if let Some(hook) = self.backfill_fault_hook.lock().unwrap().as_ref() {
                hook("afterVectors", batch_index).map_err(CorpusKitError::InvalidConfiguration)?;
            }
            self.coverage_store.mark_covered(&covered, now_millis)?;
            if let Some(hook) = self.backfill_fault_hook.lock().unwrap().as_ref() {
                hook("afterCoverage", batch_index).map_err(CorpusKitError::InvalidConfiguration)?;
            }
            // Stamp the operational bitmap for each newly-covered row. For
            // registered providers (K=0–5), update the per-row coverage slot
            // and generation stamp without touching any other bitmap field.
            let generation = self.current_basis_generation.load(Ordering::Acquire);
            let mut by_content: HashMap<String, Vec<u32>> = HashMap::new();
            for (content_id, model_id, _) in &covered {
                if let Some(k) = coverage_mask_bit_offset(model_id) {
                    by_content.entry(content_id.clone()).or_default().push(k);
                }
            }
            for (content_id, slots) in &by_content {
                if let Ok(Some(state)) = self.index_state.state(content_id) {
                    let mut new_bitmap = state.operational_bitmap;
                    for &k in slots {
                        new_bitmap = setting_coverage_slot(new_bitmap, k, generation);
                    }
                    // Ignore errors: bitmap updates are best-effort here;
                    // the coverage_store side table is the durable truth.
                    let _ = self.index_state.update_bitmap(content_id, new_bitmap);
                }
            }
            written += covered.len();
        }
        drop(guards);
        Ok(written)
    }
}
