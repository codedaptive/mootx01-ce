// ingest_batch_import.rs: `Corpus::ingest_batch_import`, the bulk-import ingest and its serial body.

use super::*;

impl Corpus {
    /// Each item is `(text, source_id, now_millis)`; `now_millis` is the
    /// instant the shared estate chunk clock stamps that item's chunks with.
    /// IMPORT-ONLY ingest — the DISCRETE bulk-import drain path, kept separate
    /// from `ingest_batch` (which the near-realtime daily-driving encode drain
    /// uses for live single captures). This does ONLY split + stamp + bundle + BM25 +
    /// source-map + maintained-counts (Windows 1 & 2 of `ingest_batch`). It does
    /// NOT bootstrap-train the basis (the batch first-basis bootstrap) and does NOT embed (Phase 2 /
    /// add_payloads): a bulk import re-trains the basis on the WHOLE corpus and
    /// embeds every chunk ONCE at the end (`Corpus::reindex`), so the encode
    /// drain's embed-now / bootstrap-train-as-you-go work — correct for a single
    /// live capture — is pure repeated waste for an import. Keeping the two paths
    /// discrete leaves daily-driving `ingest_batch` untouched. Success clears any queued permanent
    /// refusal recorded for each supplied source, on both the serial and sharded paths.
    pub fn ingest_batch_import(&self, items: &[(String, String, i64)]) -> CorpusKitResult<()> {
        if items.is_empty() {
            return Ok(());
        }
        // SQLite import splits on parallel workers, stamps all items before the
        // first bundle write, then commits canonical windows on the estate writer.
        // Only those canonical changes feed parallel postings shards, keyed with
        // the estate configuration's key. Each shard merges once through Storage;
        // duplicate submissions never produce replacement postings for held rows.
        // A stamping refusal precedes all bundle and postings writes.
        //
        // The serial per-item path remains for non-SQLite estates: only a SQLite
        // estate can attach a shard file.
        let shard_target = match &self.storage.configuration().backend {
            persistence_kit::BackendConfiguration::Sqlite { path, .. } => {
                let p = std::path::Path::new(path);
                match (p.parent(), p.file_stem()) {
                    // Estate db stem stamps every shard name so two estates
                    // sharing one directory can never collide on a shard path
                    (Some(dir), Some(stem)) => {
                        Some((dir.to_path_buf(), stem.to_string_lossy().to_string()))
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some((dir, stem)) = shard_target {
            return self.ingest_batch_import_sharded(items, &dir, &stem);
        }
        self.ingest_batch_import_serial(items)
    }

    /// The serial import body — the path for non-SQLite estates (no shard files:
    /// only a SQLite estate can attach one).
    fn ingest_batch_import_serial(&self, items: &[(String, String, i64)]) -> CorpusKitResult<()> {
        // Storage connection (bundle insert + BM25 postings + source
        // reactivation, then the maintained-counts fold), committed per
        // COMMIT_CHUNK_ITEMS so the held write lock stays bounded (same
        // rationale as ingest_batch).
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
            // One block per window, every write (BM25 postings included)
            // through the block's own handle (PERSISTENCEKIT_SPEC B-2a); the
            // source map and the counts follow the commit.
            let (inserted, derived) = self.write_bundle_window(&window, true)?;
            self.record_committed_window(&derived, &inserted)?;
        }

        // NO bootstrap train, NO embed — Corpus::reindex trains on the full corpus
        // and embeds every chunk ONCE after coverage completes.
        for (_, source_id, _) in items {
            self.clear_refused_ingest(source_id);
        }
        Ok(())
    }
}
