// reembed_chunks.rs: `Corpus::reembed_chunks`, one function of 165 lines; it stays whole under the
// small-files conversion's no-logic-change rule.

use super::*;

impl Corpus {
    /// Re-embed every chunk (binary v0 + float v1) under the GIVEN SLOT's
    /// provider, replacing any stale vectors so no duplicate rows accumulate.
    /// Re-acquires the slot's provider lock internally. Other slots' rows (keyed by a
    /// different model_id) are untouched.
    pub(super) fn reembed_chunks(
        &self,
        slot_index: usize,
        chunks: &[Chunk],
        now_millis: i64,
    ) -> CorpusKitResult<()> {
        // Batch size for the PARALLEL re-embed. Fixed (not n/cap) on purpose: it
        // makes a corpus produce MORE batches than workers, so a slow batch cannot
        // stall the pool the way exact per-core slices can (better load balancing).
        // ~3000 amortizes per-batch overhead while a realistic import (tens of
        // thousands of chunks) still keeps every worker busy. Batch COUNT scales with
        // corpus size; thread count does NOT: it is capped at embed_concurrency_cap() (corpus/embed_concurrency_cap.rs).
        const REEMBED_BATCH_SIZE: usize = 3000;

        let guard = self.slots[slot_index]
            .handle
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("provider lock poisoned".into()))?;
        let provider = guard.provider();
        let model_id = provider.model_id().to_string();
        let model_version = provider.model_version().to_string();
        // Shared, thread-safe refs captured by the embed workers. `provider` is
        // `&dyn EmbeddingProvider` (Send + Sync — embed_pair is a pure function of
        // (text, fixed basis), so concurrent &self calls are safe); the model
        // strings are borrowed read-only. Same sharing pattern as ingest_batch's
        // parallel embed phase.
        let provider_ref = provider;
        let model_id_ref = &model_id;
        let model_version_ref = &model_version;

        // Phase 1 (PARALLEL, BOUNDED): embed the fixed-size CONTIGUOUS batches on
        // a pool of at most embed_concurrency_cap() persistent workers. Workers
        // pull batch INDICES from a shared atomic counter (work-stealing), so a
        // slow batch never stalls the others; results carry their batch index and
        // are reassembled in batch order, so the flattened payload vector is
        // byte-identical to the serial path — determinism / cross-port conformance
        // preserved. A pool bounds live threads to embed_concurrency_cap(), so a very
        // large corpus cannot exhaust OS threads or stacks with one thread per batch.
        let batches: Vec<&[Chunk]> = chunks.chunks(REEMBED_BATCH_SIZE).collect();
        let n_batches = batches.len();
        let workers = self.embed_concurrency_cap().min(n_batches.max(1));
        let batches_ref = &batches;
        let next_batch = std::sync::atomic::AtomicUsize::new(0);
        let next_ref = &next_batch;
        // Progress counter: on a large corpus this phase runs many minutes; a
        // line every ~5k chunks keeps the daemon log distinguishable from a
        // hang. Atomic (batches complete concurrently); logging order may
        // interleave but counts are exact.
        const PROGRESS_STRIDE: usize = 5_000;
        let total_chunks = chunks.len();
        let embedded = std::sync::atomic::AtomicUsize::new(0);
        let embedded_ref = &embedded;
        let batch_rows: Vec<Vec<VectorPayloadInput>> = std::thread::scope(
            |scope| -> Result<Vec<Vec<VectorPayloadInput>>, CorpusKitError> {
                let handles: Vec<_> = (0..workers)
                    .map(|_| {
                        scope.spawn(
                            move || -> Result<Vec<(usize, Vec<VectorPayloadInput>)>, CorpusKitError> {
                                let mut out: Vec<(usize, Vec<VectorPayloadInput>)> = Vec::new();
                                loop {
                                    // Claim the next unprocessed batch index; exit when done.
                                    let i = next_ref
                                        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                    if i >= batches_ref.len() {
                                        break;
                                    }
                                    let batch = batches_ref[i];
                                    let mut rows: Vec<VectorPayloadInput> =
                                        Vec::with_capacity(batch.len() * 2);
                                    for chunk in batch {
                                        // Single inference pass: embed_pair returns the engram
                                        // and float vector from ONE computation.
                                        let (engram, floats) =
                                            provider_ref.embed_pair(&chunk.text).map_err(|e| {
                                                CorpusKitError::EmbeddingFailed(format!("{:?}", e))
                                            })?;
                                        // The default build stores the engram only; the pooled float is
                                        // computed for the projection and dropped (whole-record dense rows
                                        // are a whole-record float lane write).
                                        rows.push(VectorPayloadInput {
                                            item_id: chunk.id.to_string(),
                                            vector_index: 0,
                                            payload: VectorPayload::from_engram(&engram),
                                            model_id: model_id_ref.clone(),
                                            model_version: model_version_ref.clone(),
                                            filed_at_ms: now_millis,
                                        });
                                        {
                                            if !floats.is_empty() {
                                                rows.push(VectorPayloadInput {
                                                    item_id: chunk.id.to_string(),
                                                    vector_index: 1,
                                                    payload: VectorPayload::from_f32(&floats),
                                                    model_id: model_id_ref.clone(),
                                                    model_version: model_version_ref.clone(),
                                                    filed_at_ms: now_millis,
                                                });
                                            }
                                        }
                                    }
                                    let done = embedded_ref.fetch_add(
                                        batch.len(),
                                        std::sync::atomic::Ordering::Relaxed,
                                    ) + batch.len();
                                    if done / PROGRESS_STRIDE
                                        > (done - batch.len()) / PROGRESS_STRIDE
                                    {
                                        eprintln!(
                                            "[corpus] reindex: reembed {done}/{total_chunks} ({model_id_ref})"
                                        );
                                    }
                                    out.push((i, rows));
                                }
                                Ok(out)
                            },
                        )
                    })
                    .collect();
                // Reassemble by batch index → chunk order, independent of which
                // worker embedded which batch. A worker panic surfaces as an
                // error instead of aborting the join.
                let mut all: Vec<Option<Vec<VectorPayloadInput>>> =
                    (0..n_batches).map(|_| None).collect();
                for h in handles {
                    match h.join() {
                        Ok(Ok(pairs)) => {
                            for (i, rows) in pairs {
                                all[i] = Some(rows);
                            }
                        }
                        Ok(Err(e)) => return Err(e),
                        Err(_) => {
                            return Err(CorpusKitError::EmbeddingFailed(
                                "re-embed worker thread panicked".into(),
                            ))
                        }
                    }
                }
                all.into_iter()
                    .enumerate()
                    .map(|(i, slot)| {
                        slot.ok_or_else(|| {
                            CorpusKitError::EmbeddingFailed(format!(
                                "re-embed batch {i} was never produced (worker exited early)"
                            ))
                        })
                    })
                    .collect()
            },
        )?;
        drop(guard);

        // Phase 2 (SERIAL, single-writer): clear the model's ENTIRE vector set in
        // ONE bulk pass (one DB delete plus one O(n) resident-array sweep), then add
        // the freshly-embedded batch under a single transaction. Clearing per chunk
        // would rescan the resident array for every chunk, making a re-embed O(n²).
        // Clearing the whole model once keeps it O(n). A full clear and re-add also ends
        // each chunk with exactly the new vectors (no stale rows from a prior basis
        // in either lane), preserving the delete-first invariant.
        let batch: Vec<VectorPayloadInput> = batch_rows.into_iter().flatten().collect();
        self.vector_store
            .replace_model_vectors(&model_id, &batch)
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("{:?}", e)))?;
        Ok(())
    }
}
