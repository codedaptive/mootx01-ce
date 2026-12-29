// ingest_batch.rs: `Corpus::ingest_batch`, one function of 239 lines; it stays whole under the
// small-files conversion's no-logic-change rule.

use super::*;

impl Corpus {
    /// Batch ingest for the drain worker pool: ingest many sources with the
    /// embedding COMPUTE parallelized across documents (the CPU-bound cost) while
    /// the chunk/BM25/bundle/vector WRITES stay serial (single-writer). Output is
    /// identical to calling `ingest` once per item — same chunks, same vectors,
    /// same content-addressed idempotency. This is the cross-document parallelism
    /// the per-corpus ingest drain drives.
    ///
    /// First-ingest training cannot run concurrently (it mutates a slot's basis),
    /// so when a trainable slot still lacks a persisted basis the batch trains it
    /// ONCE on the full just-chunked corpus (the batch first-basis bootstrap) before the parallel embed —
    /// not item-by-item, which would train on a single document and yield a
    /// degenerate basis. Every subsequent batch (basis frozen) skips the bootstrap.
    ///
    /// Each item is `(text, source_id, now_millis)`; `now_millis` is the
    /// instant the shared estate chunk clock stamps that item's chunks with,
    /// in item order, and the filing time of that item's vectors. Success clears any queued
    /// permanent refusal recorded for each supplied source.
    pub fn ingest_batch(&self, items: &[(String, String, i64)]) -> CorpusKitResult<()> {
        if items.is_empty() {
            return Ok(());
        }

        // Phase 1 (serial): split + stamp + bundle + BM25 + source map per item,
        // in transaction windows so a bulk batch commits per chunk, not per item or
        // statement. Per-statement commits and WAL-checkpoint storms left the cores
        // idle regardless of embed parallelism.
        //
        // The window is CHUNKED, not one transaction over the whole batch: the
        // corpus shares the estate's PRIMARY SQLite connection (provision passes
        // corpus_storage = None), and SQLite is single-writer at the file level,
        // so a `BEGIN IMMEDIATE` held across thousands of rows would starve
        // concurrent LocusKit captures / the governor (busy_timeout → BUSY).
        // Committing every COMMIT_CHUNK_ITEMS bounds the held write lock to a few
        // milliseconds while still amortising the fsync/checkpoint ~chunk-fold.
        //
        // Each window is one block of bundle insert + BM25 postings + source
        // reactivation (the maintained-counts fold follows its commit), so every
        // committed window is keyword-searchable even if a later window is
        // refused. The Swift twin writes the same window shape (`writeChunkWindow`).
        let mut per_item_chunks: Vec<Vec<Chunk>> = Vec::with_capacity(items.len());

        // Storage connection, one block per item-chunk.
        for item_chunk in items.chunks(COMMIT_CHUNK_ITEMS) {
            // Split and stamp the window before acquiring its storage transaction.
            let window: Vec<(&str, i64, Vec<Chunk>)> = item_chunk
                .iter()
                .map(|(text, source_id, now_millis)| {
                    let chunks =
                        self.chunk_for_estate(text, source_id, *now_millis)?;
                    Ok((source_id.as_str(), *now_millis, chunks))
                })
                .collect::<CorpusKitResult<_>>()?;
            // Reactivate each source, insert its chunks, scrub against the transaction's
            // current frontier and index eligible canonical changes through the block's
            // own handle (PERSISTENCEKIT_SPEC B-2a). Covered physical inserts and duplicates
            // are excluded from the returned new-chunk set, so maintained counts fold only
            // new eligible inserts after commit and persist once at the batch boundary.
            let (inserted, derived) = self.write_bundle_window(&window, true)?;
            self.record_committed_window(&derived, &inserted)?;
            per_item_chunks.extend(derived);
        }

        if per_item_chunks.iter().all(Vec::is_empty) {
            for (_, source, _) in items { self.clear_refused_ingest(source); }
            return Ok(());
        }

        // First-basis bootstrap (batch-aware, between Phases 1 and 2). When a trainable slot (RI/LSA)
        // still has no persisted basis, train it ONCE on the FULL corpus now in the
        // bundle store: every chunk just inserted, not the first item alone. Training
        // on one item's chunks (often a single document) yields a degenerate basis,
        // e.g. a rank-1 LSA SVD that folds in to zero. Training is serial (it mutates
        // the slot handle) and runs BEFORE the parallel embed below, which then folds
        // every chunk onto the trained basis. A subsequent full-corpus reindex still
        // retrains on the complete corpus once a bulk import has drained; this only
        // fixes first-batch quality.
        let needs_bootstrap = self.slots.iter().try_fold(false, |acc, slot| {
            if acc {
                return Ok::<bool, CorpusKitError>(true);
            }
            if slot.fresh_basis_blob.is_some() {
                let has_basis = self
                    .basis_store
                    .trained_chunk_count(&slot.model_id, &Self::slot_model_version(slot)?)?
                    .is_some();
                Ok(!has_basis)
            } else {
                Ok(false)
            }
        })?;
        if needs_bootstrap {
            // Active chunks only — exclude removed sources from the first-basis train.
            let all_chunks = self.active_chunks()?;
            if !all_chunks.is_empty() {
                let now_secs = items[0].2 / 1000;
                for slot_index in 0..self.slots.len() {
                    if self.slots[slot_index].fresh_basis_blob.is_none() {
                        continue;
                    }
                    let already = self
                        .basis_store
                        .trained_chunk_count(
                            &self.slots[slot_index].model_id,
                            &Self::slot_model_version(&self.slots[slot_index])?,
                        )?
                        .is_some();
                    if !already {
                        // Trains on the full chunk set and installs the trained
                        // provider into the slot handle, so the embed phase folds in.
                        self.train_and_persist_basis(slot_index, &all_chunks, now_secs)?;
                    }
                }
            }
        }

        // Lock every slot handle ONCE up front and collect the provider refs.
        // Locking inside each item-thread would serialize on each slot's handle
        // Mutex (the documented trap); locking once and sharing the Send + Sync
        // `&dyn EmbeddingProvider` lets the per-item threads run truly parallel.
        let guards: Vec<_> = self
            .slots
            .iter()
            .map(|s| {
                s.handle.lock().map_err(|_| {
                    CorpusKitError::StoreUnavailable("provider lock poisoned".into())
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let providers: Vec<&dyn EmbeddingProvider> =
            guards.iter().map(|g| g.provider()).collect();
        let providers_ref = &providers;

        // Phase 2 (parallel across items): fan the embeds over `cap` worker
        // threads, each taking ONE CONTIGUOUS SLICE of ~len/cap items.
        //
        // `cap` threads are spawned once for the whole batch, and each embeds its
        // slice serially. A thread per item spent a large share of the phase in
        // spawn and join, so the per-item shape kept most cores idle. Slices are
        // contiguous and joined in spawn order, so the flattened rows are
        // byte-identical to the per-item serial path (determinism preserved).
        let cap = self.embed_concurrency_cap();
        let n = per_item_chunks.len();
        // Items per worker: ceil(n / cap) → at most `cap` contiguous slices.
        let slice_len = ((n + cap - 1) / cap).max(1);
        let per_item_rows: Vec<Vec<VectorPayloadInput>> = std::thread::scope(
            |scope| -> Result<Vec<Vec<VectorPayloadInput>>, CorpusKitError> {
                let handles: Vec<_> = per_item_chunks
                    .chunks(slice_len)
                    .enumerate()
                    .map(|(s, slice)| {
                        let base = s * slice_len;
                        scope.spawn(
                            move || -> Result<Vec<Vec<VectorPayloadInput>>, CorpusKitError> {
                                let mut slice_rows: Vec<Vec<VectorPayloadInput>> =
                                    Vec::with_capacity(slice.len());
                                for (local, chunks) in slice.iter().enumerate() {
                                    let now_millis = items[base + local].2;
                                    let mut rows: Vec<VectorPayloadInput> = Vec::with_capacity(
                                        chunks.len() * providers_ref.len() * 2,
                                    );
                                    for provider in providers_ref.iter() {
                                        for chunk in chunks {
                                            // Single inference pass: embed_pair computes the
                                            // provider's pooled vector ONCE and returns both
                                            // the binary engram and the dense float vector.
                                            let (engram, floats) = provider
                                                .embed_pair(&chunk.text)
                                                .map_err(|e| {
                                                    CorpusKitError::EmbeddingFailed(format!(
                                                        "{:?}", e
                                                    ))
                                                })?;
                                            // The default build stores the engram only; the pooled float is
                                            // computed for the projection and dropped (whole-record dense rows
                                            // are a whole-record float lane write).
                                            rows.push(VectorPayloadInput {
                                                item_id: chunk.id.to_string(),
                                                vector_index: 0,
                                                payload: VectorPayload::from_engram(&engram),
                                                model_id: provider.model_id().to_string(),
                                                model_version: provider.model_version().to_string(),
                                                filed_at_ms: now_millis,
                                            });
                                            {
                                                if !floats.is_empty() {
                                                    rows.push(VectorPayloadInput {
                                                        item_id: chunk.id.to_string(),
                                                        vector_index: 1,
                                                        payload: VectorPayload::from_f32(&floats),
                                                        model_id: provider.model_id().to_string(),
                                                        model_version: provider
                                                            .model_version()
                                                            .to_string(),
                                                        filed_at_ms: now_millis,
                                                    });
                                                }
                                            }
                                        }
                                    }
                                    slice_rows.push(rows);
                                }
                                Ok(slice_rows)
                            },
                        )
                    })
                    .collect();
                // Join in spawn order → slices reassemble in item order.
                let mut all: Vec<Vec<VectorPayloadInput>> = Vec::with_capacity(n);
                for h in handles {
                    all.extend(h.join().expect("embed worker thread panicked")?);
                }
                Ok(all)
            },
        )?;
        drop(guards);

        // Phase 3 (serial): ONE batched write for the whole drain batch (every
        // item's rows flattened, preserving item-then-chunk order). A single
        // add_payloads call collapses the per-item resident-index rebuilds into
        // one; under the drain's deferred-index window even that one rebuild is
        // deferred to burst end (publish_resident_index), so a bulk import pays
        // O(N) total index work instead of O(N²).
        let all_rows: Vec<VectorPayloadInput> = per_item_rows.into_iter().flatten().collect();

        // Phase 3 write window — storage connection: the batch's vector upserts
        // (~providers × lanes × chunks rows), committed per row-chunk instead of
        // every row autocommitting. Chunked for the same shared-connection reason
        // as Phase 1 (bound the held write lock). The resident vector-index
        // rebuild stays deferred to publish_vector_index() at burst end, so each
        // window pays only the row writes; add_payloads in deferred mode appends
        // to the resident array across calls and is safe to call per chunk.
        for row_chunk in all_rows.chunks(COMMIT_CHUNK_ROWS) {
            // One block per row-chunk; the rows go through the block's own
            // handle (PERSISTENCEKIT_SPEC B-2a).
            with_transaction(
                self.storage.as_ref(),
                IsolationLevel::Serializable,
                |txn| {
                    self.vector_store
                        .add_payloads_into(row_chunk, &txn.row_store())
                        .map_err(|e| CorpusKitError::StoreUnavailable(format!("{:?}", e)))
                },
                |e| CorpusKitError::StoreUnavailable(e.to_string()),
            )?;
        }

        // Batch boundary: persist the maintained counts + growth anchors once for
        // the whole drained batch (a single counts-blob write; autocommits).
        // `items[0].2` (first item's now) matches the first-basis bootstrap's
        // training instant above.
        self.persist_maintained_counts(items[0].2)?;
        for (_, source_id, _) in items {
            self.clear_refused_ingest(source_id);
        }
        Ok(())
    }
}
