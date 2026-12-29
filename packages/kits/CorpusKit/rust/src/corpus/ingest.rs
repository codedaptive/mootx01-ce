// ingest.rs: `Corpus::ingest`, one function of 218 lines; it stays whole under the
// small-files conversion's no-logic-change rule.

use super::*;

impl Corpus {
    /// Ingest text from a source document.
    ///
    /// The text is chunked and stored idempotently by content-addressed id within its
    /// erasure incarnation. Eligible canonical changes are indexed in BM25 and embedded
    /// as vectors. If the frontier advances after allocation, newly covered rows remain
    /// stored with their allocated ids and stamps but are scrubbed and excluded from
    /// counts and derived inputs. Reactivation resolves held canonical records rather
    /// than using submitted duplicates. Success clears any queued permanent refusal
    /// recorded for this source, including when the text yields no chunks.
    ///
    /// `now_millis`: Unix epoch in milliseconds. Supplied by the caller
    /// for determinism; never call `SystemTime::now()` inside engines. It is
    /// the instant the shared estate chunk clock stamps this call's chunks
    /// with (SPEC I-26), and the filing time of the vectors written here.
    pub fn ingest(&self, text: &str, source_id: &str, now_millis: i64) -> CorpusKitResult<()> {
        let chunks =
            self.chunk_for_estate(text, source_id, now_millis)?;
        if chunks.is_empty() {
            self.clear_refused_ingest(source_id);
            return Ok(());
        }

        let (inserted, derived) = self.write_bundle_window(&[(source_id, now_millis, chunks)], true)?;
        self.record_committed_window(&derived, &inserted)?;
        let chunks: Vec<Chunk> = derived.into_iter().flatten().collect();
        if chunks.is_empty() {
            self.clear_refused_ingest(source_id);
            return Ok(());
        }

        // Basis training uses seconds; maintained counts and vector filing keep
        // the caller's milliseconds unchanged.
        let now_secs = now_millis / 1000;

        // Fan out the embedding work across every held provider slot. For N=1 this
        // loop runs once over the default slot. Each slot embeds independently under
        // its own model_id; the VectorStore/BasisStore keys keep the N providers'
        // rows apart. `all_chunks` is loaded lazily and shared across slots that
        // take the first-ingest or growth-retrain path (the corpus snapshot is
        // identical for every provider).

        // Basis decision per trainable slot. Training on the first document only
        // would fold every later chunk onto a frozen rank-1 SVD, which collapses all
        // document and query vectors to one direction. Three states:
        //
        //   (1) No basis persisted          → first-ingest train on current corpus.
        //   (2) Basis exists, young corpus  → retrain if corpus grew to ≥ 2×
        //       (trained_chunk_count < PER_DOC_AUTO_RETRAIN_STABLE_CHUNK_THRESHOLD
        //        AND current_chunks >= trained_chunk_count * 2). Stops once the
        //        corpus is stable. Maximum ⌊log₂(THRESHOLD)⌋ retrains.
        //   (3) Basis stable (trained_chunk_count ≥ THRESHOLD) → fold-in only.
        //        Above the threshold only explicit `reindex` retrains.
        //
        // The constant gives ~6 auto-retrains max before the basis stabilises
        // (2^6 = 64 > 50), keeping the impatient path from re-training
        // indefinitely on large corpora while ensuring dense coverage on small ones.
        const PER_DOC_AUTO_RETRAIN_STABLE_CHUNK_THRESHOLD: usize = 50;

        let mut cached_all_chunks: Option<Vec<Chunk>> = None;
        // Fold-in slots are deferred to a concurrent compute phase (phase 2);
        // training (first-ingest and growth-retrain) stays serial in phase 1.
        let mut fold_in_slots: Vec<usize> = Vec::new();
        for slot_index in 0..self.slots.len() {
            // Three-state basis decision for trainable providers.
            //
            // The fresh_basis_blob presence is the trainability gate: only
            // providers that carry a factory blob (RI, LSA) enter
            // the training path. Dense-only and deterministic providers skip
            // directly to fold_in_slots.
            //
            // Borrow-checker note: model_id and model_version are extracted as
            // owned Strings in a scoped block so the slot borrow is released
            // before calling active_chunks() or train_and_persist_basis(), both
            // of which take &mut self.
            if self.slots[slot_index].fresh_basis_blob.is_some() {
                let (model_id, model_version) = {
                    let slot = &self.slots[slot_index];
                    (slot.model_id.clone(), Self::slot_model_version(slot)?)
                };

                // Only the trained count and presence matter here, so read
                // the metadata alone rather than the whole basis blob.
                let persisted = self
                    .basis_store
                    .trained_chunk_count(&model_id, &model_version)?;

                let needs_retrain: bool = if persisted.is_none() {
                    // Case (1): no basis yet — first-ingest train.
                    true
                } else if let Some(trained_chunk_count) = persisted {
                    if trained_chunk_count < PER_DOC_AUTO_RETRAIN_STABLE_CHUNK_THRESHOLD {
                        // Case (2): young basis — check 2× growth.
                        // Load corpus lazily (shared across slots for this ingest).
                        if cached_all_chunks.is_none() {
                            cached_all_chunks = Some(self.active_chunks()?);
                        }
                        let current_count = cached_all_chunks
                            .as_ref()
                            .expect("just populated")
                            .len();
                        current_count >= trained_chunk_count * 2
                    } else {
                        // Case (3): stable basis — fold-in only.
                        false
                    }
                } else {
                    // persisted.is_some() but the if-let arm didn't match —
                    // impossible in safe Rust, but satisfies the exhaustiveness check.
                    false
                };

                if needs_retrain {
                    if cached_all_chunks.is_none() {
                        // Active chunks only — exclude removed sources from the train.
                        cached_all_chunks = Some(self.active_chunks()?);
                    }
                    let all_chunks = cached_all_chunks.as_ref().expect("just populated");
                    // Train a fresh basis + persist, then re-embed the whole
                    // corpus under the freshly-trained basis so all chunks share
                    // the same basis direction space.
                    self.train_and_persist_basis(slot_index, all_chunks, now_secs)?;
                    self.reembed_chunks(slot_index, all_chunks, now_millis)?;
                    continue;
                }
            }

            // Fold-in path: basis is stable or provider is not trainable. Embed
            // only the NEW chunks; deferred to the concurrent compute phase below
            // (`embed_float` projects new chunks onto the frozen basis — no retrain
            // — for trainable providers).
            fold_in_slots.push(slot_index);
        }

        // Phase 2: compute the fold-in slots CONCURRENTLY via scoped threads.
        // Each provider slot is independent (its own handle Mutex, model_id, and
        // rows), so one thread per slot holds that slot's lock and runs embed_pair
        // — the dominant CPU cost — in parallel. Providers are Send + Sync. The
        // WRITES stay serial: add_payloads locks the VectorStore's internal Mutex
        // and SQLite is single-writer. Determinism: each slot's rows are built in
        // chunk order (binary v0 then float v1) and written in slot order, so
        // stored rows are byte-identical to the serial path. The chunk.id ==
        // vector.item_id join is maintained here (sealed-vector principle).
        if !fold_in_slots.is_empty() {
            let chunks_ref = &chunks;
            let slots_ref = &self.slots;
            let cap = self.embed_concurrency_cap();
            // Embed fold-in slots concurrently, throttled to `cap`: foreground
            // fans across all cores, background to ~a quarter. Slots are processed in
            // contiguous batches of `cap` (a barrier between batches), preserving slot
            // order so the flattened write stays deterministic.
            let mut per_slot_rows: Vec<Vec<VectorPayloadInput>> =
                Vec::with_capacity(fold_in_slots.len());
            for batch in fold_in_slots.chunks(cap) {
                let batch_rows: Vec<Vec<VectorPayloadInput>> = std::thread::scope(
                    |scope| -> Result<Vec<Vec<VectorPayloadInput>>, CorpusKitError> {
                        let handles: Vec<_> = batch
                            .iter()
                            .map(|&slot_index| {
                                scope.spawn(move || -> Result<Vec<VectorPayloadInput>, CorpusKitError> {
                                    let guard = slots_ref[slot_index].handle.lock().map_err(|_| {
                                        CorpusKitError::StoreUnavailable("provider lock poisoned".into())
                                    })?;
                                    let provider = guard.provider();
                                    let mut rows: Vec<VectorPayloadInput> =
                                        Vec::with_capacity(chunks_ref.len() * 2);
                                    for chunk in chunks_ref {
                                        // Single inference pass: embed_pair computes the
                                        // provider's pooled vector ONCE and returns both
                                        // the binary engram and the dense float vector.
                                        let (engram, floats) =
                                            provider.embed_pair(&chunk.text).map_err(|e| {
                                                CorpusKitError::EmbeddingFailed(format!("{:?}", e))
                                            })?;
                                        // The default build stores the engram only; the pooled float is
                                        // computed for the projection and dropped (whole-record dense rows
                                        // are a whole-record float lane write).
                                        // Binary engram row (vector_index=0) — always written.
                                        rows.push(VectorPayloadInput {
                                            item_id: chunk.id.to_string(),
                                            vector_index: 0,
                                            payload: VectorPayload::from_engram(&engram),
                                            model_id: provider.model_id().to_string(),
                                            model_version: provider.model_version().to_string(),
                                            filed_at_ms: now_millis,
                                        });
                                        {
                                            // Float lane: vector_index=1 (kind=float32),
                                            // present only when the provider's float lane is live
                                            // and the chunk resolved (`floats` non-empty).
                                            if !floats.is_empty() {
                                                rows.push(VectorPayloadInput {
                                                    item_id: chunk.id.to_string(),
                                                    vector_index: 1,
                                                    payload: VectorPayload::from_f32(&floats),
                                                    model_id: provider.model_id().to_string(),
                                                    model_version: provider.model_version().to_string(),
                                                    filed_at_ms: now_millis,
                                                });
                                            }
                                        }
                                    }
                                    Ok(rows)
                                })
                            })
                            .collect();
                        handles
                            .into_iter()
                            .map(|h| h.join().expect("embed worker thread panicked"))
                            .collect()
                    },
                )?;
                per_slot_rows.extend(batch_rows);
            }
            // One batched write for the whole document (all provider slots
            // flattened). A single add_payloads call means a single resident-index
            // rebuild for the document instead of one per slot; under the drain's
            // deferred-index window the rebuild is deferred to burst end entirely.
            let all_rows: Vec<VectorPayloadInput> =
                per_slot_rows.into_iter().flatten().collect();
            if !all_rows.is_empty() {
                self.vector_store
                    .add_payloads(&all_rows)
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("{:?}", e)))?;
            }
        }

        // Batch boundary: persist the maintained counts + growth anchors once for
        // this document (not per chunk).
        self.persist_maintained_counts(now_millis)?;
        self.clear_refused_ingest(source_id);
        Ok(())
    }
}
