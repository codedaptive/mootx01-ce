// Record filed-date tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup record_filed_date_tests's child test modules share; one file keeps the helpers they share.
//! Filed-date gates G1-G7 (ruling S-202).
//!
//! A vector row carries the filed date of the record it embeds. The filed date is the
//! record's own date from its source, never the instant a reindex, backfill or drain runs.
//! Timestamps that describe the write keep the write instant: counts, coverage and
//! index-state `updated_at`. The queue stamp `submitted_at` is the enqueue instant.
//!
//! The fixture stores each record through the standalone document store, so the record's
//! filed date is that store's `created_at`. Every gate reads the stored value back from the
//! estate file (`vectors.filed_at`, `corpus_provider_counts.updated_at`) or from the queue
//! (`submitted_at`), so a value cannot pass by matching a cached copy.

use crate::scratch::ScratchDir;
use corpus_kit::corpus_provider_counts_store::{CorpusProviderCountsStore, PersistedCounts};
use corpus_kit::{
    content_digest, ContentIndexJob, CorpusContentChange, CorpusContentConfiguration,
    CorpusContentEngine, CorpusContentSource, CorpusContentStore, CorpusDocumentStore,
    CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
};
use corpus_kit_providers::RandomIndexingProvider;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage, StoragePredicate,
    TypedValue,
};
use queuekit::drain_lease::DrainLease;
use queuekit::persistencekit::PersistenceKitBackend;
use queuekit::{Job, JobId, QueueBackend, StreamId, HLC};
use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;

/// The filed date of the records (epoch milliseconds).
const T_FILE: i64 = 1_000_000;
/// The instant of a later write, reindex or drain. Far after every filed date.
const T_WRITE: i64 = 9_000_000_000;

/// `vectors.filed_at` for `T_FILE`: ISO8601 TEXT with milliseconds.
const FILED_T_FILE: &str = "1970-01-01T00:16:40.000Z";
/// `vectors.filed_at` for `T_FILE + 1_000`.
const FILED_T_FILE_PLUS_1S: &str = "1970-01-01T00:16:41.000Z";

const TEXT_A: &str = "harbour ferry note about the tide and the crossing";
const TEXT_B: &str = "copper lantern on the orchard wall in winter";
const TEXT_C: &str = "signal bridge over the meadow market engine";

/// A SQLite estate at `path`: the backend production uses, and the file the raw reads open.
fn sqlite_storage(path: &str) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    Arc::new(SqliteStorage::new(config).expect("open sqlite"))
}

/// A standalone whole-content engine over `storage`.
fn standalone(storage: Arc<dyn Storage>, models: Vec<EmbeddingModelConfig>) -> Arc<CorpusContentEngine> {
    Arc::new(CorpusContentEngine::standalone_on(storage, models).expect("standalone engine"))
}

fn deterministic() -> Vec<EmbeddingModelConfig> {
    vec![EmbeddingModelConfig::Deterministic]
}

/// The trainable RandomIndexing model: it owns a basis, a counts row and a retrain path.
fn random_indexing() -> Vec<EmbeddingModelConfig> {
    vec![EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) }]
}

/// Stores `text` as record `id`, filed at `filed_at`, without indexing it.
fn put_unindexed(storage: &Arc<dyn Storage>, id: &str, text: &str, filed_at: i64) {
    CorpusContentStore::put(&CorpusDocumentStore::new(Arc::clone(storage)), text, id, filed_at)
        .expect("put canonical document");
}

/// The `filed_at` text of every `vectors` row of `item_id`, read from the estate file.
fn filed_at_rows(path: &str, item_id: &str) -> Vec<String> {
    let connection = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("sqlite initialisation refused")
        .expect("open read-only");
    let mut statement = connection
        .prepare("SELECT filed_at, typeof(filed_at) FROM vectors WHERE item_id = ?1")
        .expect("prepare vector read-back");
    let rows: Vec<(String, String)> = statement
        .query_map([item_id], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("query vector rows")
        .collect::<Result<_, _>>()
        .expect("decode vector rows");
    rows.into_iter()
        .map(|(filed_at, storage_type)| {
            assert_eq!(storage_type, "text", "filed_at is stored as TEXT");
            filed_at
        })
        .collect()
}

/// Every vector row of `item_id` is filed at `expected`, and the item has at least one row.
fn assert_filed_at(path: &str, item_id: &str, expected: &str) {
    let filed = filed_at_rows(path, item_id);
    assert!(!filed.is_empty(), "{item_id} must have vector rows");
    assert!(
        filed.iter().all(|at| at == expected),
        "every vector row of {item_id} must be filed at its record's date {expected}, found {filed:?}"
    );
}

/// The estate's queue sibling, opened the way the engine opens it: a new instance with
/// QueueKit's schema opened on it, since an instance reads only the tables declared on it.
fn queue_backend(storage: &Arc<dyn Storage>) -> PersistenceKitBackend {
    let config = storage.configuration().queue_sibling("queue.sqlite").expect("queue sibling");
    let queue_storage = SqliteStorage::new(config).expect("open queue sibling");
    PersistenceKitBackend::open_schema(&queue_storage).expect("open queue schema");
    PersistenceKitBackend::new(Arc::new(queue_storage))
}

/// Holds the encode stream's drain lease, so the background worker stays off the queue and
/// the test drains it by hand. The heartbeat is far in the future, so no time is waited on.
fn hold_encode_lease(dir: &Path) -> DrainLease {
    let lease = DrainLease::new(dir, "encode", format!("pid-{}-filed-date-test", std::process::id()));
    assert!(lease.try_acquire(1e20), "the test takes the encode lease");
    lease
}

/// `vectors.filed_at` for `T_FILE + 2_000`.
const FILED_T_FILE_PLUS_2S: &str = "1970-01-01T00:16:42.000Z";

const TEXT_D: &str = "ferry timetable for the winter tide";

/// An index pass between the filed dates and `T_WRITE`.
const T_INDEX: i64 = 1_500_000;

/// The `updated_at` of the counts row for (`model_id`, `model_version`) read raw from the estate
/// file, decoded to epoch milliseconds. The column is TEXT ISO8601, so the raw text is the
/// evidence of the instant the store wrote, independent of the typed decode path.
fn counts_updated_at_millis(path: &str, model_id: &str, model_version: &str) -> i64 {
    let connection = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("sqlite initialisation refused")
        .expect("open read-only");
    let (text, storage_type): (String, String) = connection
        .query_row(
            "SELECT updated_at, typeof(updated_at) FROM corpus_provider_counts \
             WHERE model_id = ?1 AND model_version = ?2",
            [model_id, model_version],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("read the counts row back from the estate file");
    assert_eq!(storage_type, "text", "counts updated_at is stored as TEXT");
    persistence_kit::timestamp::parse_iso8601(&text)
        .unwrap_or_else(|| panic!("counts updated_at {text:?} is not ISO8601"))
}

/// An upsert job for record `id` with the digest of `text`.
fn upsert(id: &str, text: &str) -> ContentIndexJob {
    ContentIndexJob::from_change(
        &CorpusContentChange::Upsert { id: id.into(), revision: 1, digest: content_digest(text) },
        None,
    )
}

/// The encode stream's pending and claimed jobs, read without claiming any.
fn live_jobs(storage: &Arc<dyn Storage>) -> Vec<Job> {
    queue_backend(storage)
        .live_jobs(&StreamId("encode".to_string()))
        .expect("read the live jobs")
}

mod capture_date_and_reindex;
mod drain;
mod legacy_and_attached;
