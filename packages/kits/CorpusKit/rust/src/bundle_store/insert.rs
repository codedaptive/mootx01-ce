// insert.rs: the chunk batch insert, on the store's handle or a transaction's.

use super::{corpus_root_uuid, corpus_uuid, rollup_corpus_merkle_root, BundleStore};
use crate::chunk::Chunk;
use crate::error::{CorpusKitError, CorpusKitResult};
use intellectus_lib::{report, StatSample};
use persistence_kit::{HashingRowStore, RowStore, StorageError, TypedValue};
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

impl BundleStore {
    /// Insert a batch of chunks. Idempotent on primary key: re-inserting a chunk with the same
    /// id is a no-op. The idempotent path is a plain insert that tolerates a duplicate-key
    /// rejection rather than an upsert: the primary-key constraint raises
    /// `StorageError::DuplicateKey`, which is caught here as the documented no-op. The first
    /// write of a given id wins; chunks are immutable and content-addressed.
    ///
    /// The chunks table is not append-only, so the bounded erasure scrub
    /// (`scrub_covered`) can clear a chunk's text and content hash in place.
    ///
    /// Telemetry: emits `corpuskit.ingest.latency_ms` and
    /// `corpuskit.ingest.chunk_count` when monitoring is enabled.
    /// Both are emitted at the operation boundary after the last insert
    /// attempt completes. Off-path: single `AtomicBool::load + branch`
    /// per call via the `report!` macro.
    ///
    /// `now_millis` is the write's instant, Unix epoch milliseconds: every row's `created_at` takes
    /// it, and the store reads no wall clock for it.
    ///
    /// Returns the subset actually inserted (new ids), in input order. Duplicate-key no-ops are
    /// excluded, so callers that maintain derived per-chunk state (the maintained provider counts)
    /// fold only over the new chunks and do not double-count on re-ingest.
    pub fn insert(&self, chunks: &[Chunk], now_millis: i64) -> CorpusKitResult<Vec<Chunk>> {
        self.insert_with(chunks, now_millis, self.hashing_row_store.as_ref(), self.storage.row_store().as_ref())
    }

    /// `insert`, with every row written, and the corpus Merkle roots read and
    /// rolled up, through `rows`: pass a transaction block's
    /// `txn.row_store()` when the insert is part of a caller's block, so every
    /// row is in that transaction on every backend. The hashing decorator then
    /// wraps `rows` (PERSISTENCEKIT_SPEC B-2a).
    pub fn insert_into(&self, chunks: &[Chunk], now_millis: i64, rows: &Arc<dyn RowStore>) -> CorpusKitResult<Vec<Chunk>> {
        let hashing =
            HashingRowStore::new(Arc::clone(rows), Self::hash_config(Arc::clone(&self.parent_chain_cache)), None);
        self.insert_with(chunks, now_millis, &hashing, rows.as_ref())
    }

    /// The insert body: `hashing` writes the chunk rows, `rows` serves the
    /// Merkle rollup.
    fn insert_with(
        &self,
        chunks: &[Chunk],
        now_millis: i64,
        hashing: &dyn RowStore,
        rows: &dyn RowStore,
    ) -> CorpusKitResult<Vec<Chunk>> {
        if chunks.is_empty() {
            return Ok(Vec::new());
        }
        let mut inserted: Vec<Chunk> = Vec::with_capacity(chunks.len());
        // Capture start time before the I/O. The computed latency is
        // forwarded to the sink only when monitoring is enabled (inside
        // the report! macro's if-enabled guard).
        let start_ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);

        // `created_at` is epoch milliseconds: `TypedValue::Timestamp` is a millisecond codec
        // (`persistence_kit::sqlite`). Seconds here would file every chunk in 1970.
        let root_uuid = corpus_root_uuid();
        for chunk in chunks {
            let metadata_json = serde_json::to_vec(&chunk.metadata)
                .map_err(|e| CorpusKitError::EncodingFailure(format!("metadata: {}", e)))?;
            let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
            values.insert("id".into(), TypedValue::Uuid(chunk.id));
            values.insert(
                "source_id".into(),
                TypedValue::Text(chunk.source_id.clone()),
            );
            values.insert(
                "start_offset".into(),
                TypedValue::Int(chunk.start_offset as i64),
            );
            values.insert("length".into(), TypedValue::Int(chunk.length as i64));
            values.insert("text".into(), TypedValue::Text(chunk.text.clone()));
            values.insert("hlc".into(), TypedValue::Hlc(chunk.hlc));
            values.insert("physical_time".into(), TypedValue::Int(chunk.hlc.physical_time));
            values.insert("logical_count".into(), TypedValue::Int(i64::from(chunk.hlc.logical_count)));
            values.insert("node_id".into(), TypedValue::Int(i64::from(chunk.hlc.node_id)));
            values.insert("metadata".into(), TypedValue::Json(metadata_json));
            values.insert("created_at".into(), TypedValue::Timestamp(now_millis));
            // Pre-populate parent chain cache so the synchronous
            // HashParentChainProvider callback can map this chunk
            // to its corpus-level parent in the Merkle tree.
            let c_uuid = corpus_uuid(&chunk.source_id);
            self.parent_chain_cache.set(chunk.id, c_uuid, root_uuid);
            match hashing.insert("chunks", values) {
                Ok(_) => inserted.push(chunk.clone()),
                // Idempotent no-op: the chunk is already stored. Chunks
                // are immutable, so there is nothing to reconcile. NOT pushed to
                // `inserted` — derived per-chunk state must not double-count it.
                Err(StorageError::DuplicateKey { .. }) => {}
                Err(e) => return Err(CorpusKitError::StoreUnavailable(e.to_string())),
            }
        }
        self.parent_chain_cache.clear();

        // Recompute per-corpus Merkle roots for all affected sources.
        let affected_sources: HashSet<String> = chunks.iter().map(|c| c.source_id.clone()).collect();
        for source_id in &affected_sources {
            rollup_corpus_merkle_root(source_id, rows)?;
        }

        // Emit ingest telemetry at the operation boundary, after all
        // insert attempts complete (including idempotent no-ops). The
        // report! macro evaluates its argument only when monitoring is
        // enabled; when disabled it is a single AtomicBool load + branch.
        //
        // corpuskit.ingest.latency_ms: wall time for the full batch insert.
        // corpuskit.ingest.chunk_count: chunks in the batch (incl. no-ops).
        let end_ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);
        let chunk_count = chunks.len();
        report!(StatSample::metric(
            "corpuskit.ingest.latency_ms".to_string(),
            (end_ts - start_ts) * 1000.0,
            [("kit".to_string(), "CorpusKit".to_string())]
                .into_iter().collect(),
            end_ts,
        ));
        report!(StatSample::metric(
            "corpuskit.ingest.chunk_count".to_string(),
            chunk_count as f64,
            [("kit".to_string(), "CorpusKit".to_string())]
                .into_iter().collect(),
            end_ts,
        ));

        Ok(inserted)
    }
}
