// Bulk re-embed tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup bulk_reembed_tests's child test modules share; one file keeps the helpers they share.
//! The whole-estate re-embed (`reindex`) is a bulk pass: ids walk in large
//! chunks, each chunk is embedded in parallel and written as ONE transaction,
//! automatic WAL checkpoints are suspended, and one checkpoint ends the pass.
//!
//!   b1. Chunk size changes nothing but the commit count: vectors, coverage
//!       and checkpoints written with 1-record chunks equal those written
//!       with one chunk.
//!   b2. A pass over N records commits ceil(N / chunk) transactions writing
//!       re-embed tables and runs exactly one end-of-pass checkpoint.
//!   b3. A pass interrupted mid-way leaves the records it had not finished
//!       with their old checkpoint and coverage, and the next pass completes.

use corpus_kit::{
    content_digest, CorpusContentChangeBatch, CorpusContentConfiguration, CorpusContentEngine,
    CorpusContentId, CorpusContentRecord, CorpusContentSource, CorpusIndexUnitPolicy,
    CorpusKitError, CorpusOperatingMode, EmbeddingModelConfig,
};
use corpus_kit_providers::RandomIndexingProvider;
use persistence_kit::{
    dataset_store::DatasetStore,
    maintenance::{MaintenanceError, MaintenanceProgress, MaintenanceReport},
    AuditLog, BackendConfiguration, BlobStore, EstateConfiguration,
    InventorySnapshot, InventorySnapshotLimits, InventorySnapshotResult, IsolationLevel,
    OrderClause, RowHandle, RowStore, SchemaDeclaration, SchemaKitRenameOutcome,
    SchemaLedgerVersion, SqliteStorage, Storage, StorageObserver, StoragePredicate,
    StorageResult, StorageRow, StorageTransaction, TypedValue,
};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

const WORDS: [&str; 12] = [
    "harbour", "ferry", "tide", "lantern", "orchard", "winter", "market", "copper", "bridge",
    "signal", "meadow", "engine",
];

struct TempDir(PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch() -> (Arc<SqliteStorage>, TempDir) {
    let dir = std::env::temp_dir().join(format!("bulk-reembed-rs-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("estate.sqlite3").to_string_lossy().into_owned();
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    ))
    .expect("open sqlite");
    (Arc::new(storage), TempDir(dir))
}

/// In-memory source whose batched reads can be made to fail from the Nth on.
struct BulkSource {
    records: Mutex<BTreeMap<String, CorpusContentRecord>>,
    batch_reads: AtomicUsize,
    /// Batched reads allowed before `records_for` fails; `usize::MAX` = never.
    reads_allowed: AtomicUsize,
}

impl BulkSource {
    fn new(count: usize) -> Arc<Self> {
        let source = Arc::new(Self {
            records: Mutex::new(BTreeMap::new()),
            batch_reads: AtomicUsize::new(0),
            reads_allowed: AtomicUsize::new(usize::MAX),
        });
        for i in 0..count {
            let text = (0..8)
                .map(|k| WORDS[(i * 5 + k * 3) % WORDS.len()])
                .collect::<Vec<_>>()
                .join(" ")
                + &format!(" note{i}");
            source.records.lock().unwrap().insert(
                format!("doc-{i:03}"),
                CorpusContentRecord {
                    id: format!("doc-{i:03}"),
                    revision: 1,
                    digest: content_digest(&text),
                    text,
                    filed_at_millis: 1_000,
                    dense_composition_text: None,
                    ssc_facts: None,
                },
            );
        }
        source
    }
}

impl CorpusContentSource for BulkSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        Ok(self.records.lock().unwrap().get(id).cloned())
    }
    fn records_for(&self, ids: &[&str]) -> Result<HashMap<String, CorpusContentRecord>, CorpusKitError> {
        let reads = self.batch_reads.fetch_add(1, Ordering::SeqCst);
        if reads >= self.reads_allowed.load(Ordering::SeqCst) {
            return Err(CorpusKitError::StoreUnavailable("forced batched-read failure".into()));
        }
        let records = self.records.lock().unwrap();
        Ok(ids.iter().filter_map(|id| records.get(*id).map(|r| (id.to_string(), r.clone()))).collect())
    }
    fn changes(&self, _cursor: Option<&str>, _limit: usize) -> Result<CorpusContentChangeBatch, CorpusKitError> {
        Ok(CorpusContentChangeBatch::empty())
    }
    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        Ok(self.records.lock().unwrap().keys().cloned().collect())
    }
}

fn engine(storage: Arc<dyn Storage>, source: Arc<BulkSource>) -> CorpusContentEngine {
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("configuration");
    CorpusContentEngine::open(
        storage,
        config,
        source as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) }],
    )
    .expect("engine open")
}

fn text_of(value: Option<&TypedValue>) -> String {
    match value {
        Some(TypedValue::Text(s)) => s.clone(),
        other => format!("{other:?}"),
    }
}

const T1: i64 = 1_755_000_000_000;

fn fnv(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h = (h ^ *b as u64).wrapping_mul(0x100000001b3);
    }
    h
}

/// Canonical text of every derived row: vectors (with payload hash), coverage,
/// and index-state checkpoints, sorted.
fn derived_rows(storage: &dyn Storage) -> Vec<String> {
    let rows = storage.row_store();
    let mut lines = Vec::new();
    for row in rows.query("vectors", None, &[], None, None).unwrap() {
        let payload = match row.get("payload") {
            Some(TypedValue::Blob(b)) => fnv(b),
            _ => 0,
        };
        lines.push(format!(
            "v|{}|{:?}|{}|{:?}|{payload}",
            text_of(row.get("item_id")), row.get("vector_index"), text_of(row.get("model_id")),
            row.get("generation")
        ));
    }
    for row in rows.query("corpus_provider_coverage", None, &[], None, None).unwrap() {
        lines.push(format!(
            "c|{}|{}|{}",
            text_of(row.get("content_id")), text_of(row.get("model_id")), text_of(row.get("basis_digest"))
        ));
    }
    for row in rows.query("corpus_index_state", None, &[], None, None).unwrap() {
        lines.push(format!(
            "s|{}|{:?}|{}|{:?}",
            text_of(row.get("content_id")), row.get("revision"), text_of(row.get("digest")),
            row.get("operational_bitmap")
        ));
    }
    lines.sort();
    lines
}

/// `updated_at` of every row of `table`, by content id, as text.
fn stamps(storage: &dyn Storage, table: &str) -> HashMap<String, String> {
    storage
        .row_store()
        .query(table, None, &[], None, None)
        .unwrap()
        .into_iter()
        .filter_map(|row| {
            let id = text_of(row.get("content_id"));
            row.get("updated_at").map(|v| (id, format!("{v:?}")))
        })
        .collect()
}

const T2: i64 = 1_755_000_100_000;

const T3: i64 = 1_755_000_200_000;

mod counting_storage;
use counting_storage::*;

mod commit_chunks;
mod interrupted_pass;
