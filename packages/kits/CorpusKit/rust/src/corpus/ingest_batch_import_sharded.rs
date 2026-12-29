// ingest_batch_import_sharded.rs: `Corpus::ingest_batch_import_sharded`, the sharded bulk-import body.

use super::*;

impl Corpus {
    /// The EXT-4 sharded import body — see `ingest_batch_import`.
    /// `estate_stem` is the estate db filename stem; it stamps shard names.
    pub(super) fn ingest_batch_import_sharded(
        &self,
        items: &[(String, String, i64)],
        shard_dir: &std::path::Path,
        estate_stem: &str,
    ) -> CorpusKitResult<()> {
        use crate::engine::inverted_index_store::IngestPostingsShard;

        // Sweep stale shards from a CRASHED prior import of THIS estate (name
        // prefix carries the estate stem, so other estates' live shards in a
        // shared directory are never touched). Safe under the import drain
        // lease, which serializes imports per estate; a concurrent same-estate
        // import is a caller bug that the exclusive create below surfaces.
        let stale_prefix = format!("import-shard-{estate_stem}-");
        if let Ok(entries) = std::fs::read_dir(shard_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with(&stale_prefix) {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }

        // Split on bounded workers using one frontier snapshot, then raise only input-source
        // floors and stamp every item before any canonical write. Postings shards use only
        // committed eligible canonical insert/reactivation results, never submitted duplicates.
        let frontiers = crate::erasure_store::folded_in(self.storage.row_store().as_ref())?;
        let frontiers_ref = &frontiers;
        type SliceOut = (usize, Vec<Vec<Chunk>>);
        let slices: Vec<_> = items.chunks(Self::IMPORT_SHARD_ITEMS).collect();
        let n_slices = slices.len();
        let workers = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(n_slices.max(1));
        let slices_ref = &slices;
        let next_slice = std::sync::atomic::AtomicUsize::new(0);
        let next_ref = &next_slice;
        let worker_outs = std::thread::scope(|scope| -> CorpusKitResult<Vec<Vec<SliceOut>>> {
            let handles: Vec<_> = (0..workers).map(|_| scope.spawn(move || {
                let mut outs = Vec::new();
                loop {
                    let i = next_ref.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= slices_ref.len() { break; }
                    let per_item = slices_ref[i].iter().map(|(text, source, _)|
                        split_chunks_with_frontier(text, source, ChunkerConfiguration::default(), frontiers_ref.get(source).copied())
                    ).collect();
                    outs.push((i, per_item));
                }
                outs
            })).collect();
            handles.into_iter().map(|handle| handle.join()
                .map_err(|_| CorpusKitError::StoreUnavailable("import split worker panicked".into()))).collect()
        })?;

        // Restore item order independently of worker scheduling.
        let mut slice_slots: Vec<Option<Vec<Vec<Chunk>>>> = (0..n_slices).map(|_| None).collect();
        for outs in worker_outs {
            for (i, per_item) in outs { slice_slots[i] = Some(per_item); }
        }
        let mut slice_outs: Vec<Vec<Vec<Chunk>>> = slice_slots
            .into_iter()
            .enumerate()
            .map(|(i, slot)| {
                slot.ok_or_else(|| {
                    CorpusKitError::StoreUnavailable(format!(
                        "import slice {i} was never produced (worker exited early)"
                    ))
                })
            })
            .collect::<CorpusKitResult<_>>()?;

        // Raise this import's clock only for captured frontiers of input sources, not unrelated
        // facts in the snapshot. An existing shared-clock floor still applies, including a terminal
        // floor already installed by receipt or seeding; this loop never lowers it.
        for (_, source, _) in items {
            if let Some(frontier) = frontiers.get(source) { self.estate_clocks.raise_chunks(*frontier)?; }
        }
        // Single writer, stamping phase: stamp every item above those floors, in item order
        // at the item's instant, before any bundle window is written. A refusal here
        // (CounterExhausted) leaves none of this import's bundle rows or postings shards.
        for (per_item, slice) in slice_outs.iter_mut().zip(&slices) {
            for (chunks, (_, _source_id, now)) in per_item.iter_mut().zip(slice.iter()) {
                #[cfg(test)]
                crate::corpus_ingest_queue::fire_ingest_attempt_hook(_source_id)?;
                self.estate_clocks.stamp_chunks(chunks, *now)?;
            }
        }

        // Bundle windows: bundle rows through the estate connection, committed
        // per COMMIT_CHUNK_ITEMS, each window with the serial path's reactivation,
        // source-map and maintained-count side effects. Keyword postings are not
        // in these windows: they are merged from the shards after the last one.
        let all_chunks: Vec<(&str, i64, &Vec<Chunk>)> = slice_outs
            .iter()
            .zip(slices.iter())
            .flat_map(|(per_item, slice)| {
                slice
                    .iter()
                    .map(|(_, source_id, now)| (source_id.as_str(), *now))
                    .zip(per_item.iter())
                    .map(|((source_id, now), chunks)| (source_id, now, chunks))
            })
            .collect();
        let mut canonical = Vec::new();
        for window in all_chunks.chunks(COMMIT_CHUNK_ITEMS) {
            let window: Vec<_> = window.iter().map(|(source, now, chunks)| (*source, *now, (*chunks).clone())).collect();
            let (inserted, derived) = self.write_bundle_window(&window, false)?;
            self.record_committed_window(&derived, &inserted)?;
            canonical.extend(derived.into_iter().flatten());
        }
        let shards = std::thread::scope(|scope| -> CorpusKitResult<Vec<_>> {
            let handles: Vec<_> = canonical.chunks(canonical.len().div_ceil(workers).max(1)).enumerate().map(|(i, chunks)| {
                scope.spawn(move || -> CorpusKitResult<_> {
                    let mut postings = Vec::with_capacity(chunks.len());
                    let path = shard_dir.join(format!("import-shard-{estate_stem}-w{i}.sqlite")).to_string_lossy().to_string();
                    let mut shard = IngestPostingsShard::create(&path, self.storage.configuration())
                        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
                    for chunk in chunks {
                        let tokens = default_keyword_tokens(&chunk.text);
                        let mut tf = std::collections::HashMap::new();
                        for token in &tokens { *tf.entry(token.clone()).or_insert(0) += 1; }
                        if tokens.is_empty() { continue; }
                        let id = chunk.id.to_string();
                        shard.add(&id, &tf, tokens.len());
                        postings.push((id, tf, tokens.len()));
                    }
                    let path = shard.finish().map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
                    Ok((path, postings))
                })
            }).collect();
            handles.into_iter().map(|handle| handle.join()
                .map_err(|_| CorpusKitError::StoreUnavailable("import shard worker panicked".into()))?).collect()
        })?;
        for (path, postings) in shards {
            self.inverted_index.merge_shard(&path, &postings)
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("shard merge: {e:?}")))?;
            IngestPostingsShard::remove_file(&path);
        }
        // NO bootstrap train, NO embed — Corpus::reindex trains on the full
        // corpus and embeds every chunk ONCE after coverage completes.
        for (_, source_id, _) in items {
            self.clear_refused_ingest(source_id);
        }
        Ok(())
    }
}
