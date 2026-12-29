use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use corpus_kit::bundle_store::BundleStore;
use corpus_kit::corpus::{Corpus, EmbeddingModelConfig};
use corpus_kit::reindex_latch::{reindex_required, REINDEX_MANIFEST_KEY};
use corpus_kit::{
    CorpusContentConfiguration, CorpusContentEngine, CorpusContentSource, CorpusContentStore,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusKitError, CorpusOperatingMode,
};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    AuditLog, BackendConfiguration, BlobStore, Column, ColumnDeclaration, EstateConfiguration,
    IsolationLevel, OrderClause, RowHandle, RowStore, SchemaDeclaration, SchemaKitRenameOutcome,
    SchemaLedgerVersion, SqliteStorage, Storage, StorageError, StorageObserver,
    StoragePredicate, StorageResult, StorageRow, StorageTransaction, TableDeclaration,
    TypedValue,
};
use queuekit::backend::{QueueBackend, WatchHandler};
use queuekit::error::QueueError;
use queuekit::facade::QueueKit;
use queuekit::job::{ArtifactRef, Job, JobId, ObservationStatus, SessionId, StreamId};
use queuekit::persistencekit::PersistenceKitBackend;
use uuid::Uuid;

use crate::scratch::ScratchDir;
use crate::serial::shared_lock;
mod latch_fixtures;
use latch_fixtures::*;
mod readonly_fixtures;
use readonly_fixtures::*;

/// Every write and index instant in this module's tests (epoch milliseconds). Never the wall clock.
const NOW: i64 = 1_790_000_000_000;

/// The text the refusing wrapper puts in each refusal, so a red run names its cause.
const UNDECLARED: &str = "UNDECLARED_TABLE";

// ── Estate helpers ─────────────────────────────────────────────────────────

/// A new SqliteStorage instance over `path`. Two calls with one path give two
/// instances over one database file, each with its own declaration registry.
fn sqlite(path: &str, estate: Uuid) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        estate,
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    Arc::new(SqliteStorage::new(config).expect("open SQLite storage"))
}

fn attached_configuration() -> CorpusContentConfiguration {
    CorpusContentConfiguration::new(CorpusOperatingMode::Attached, CorpusIndexUnitPolicy::WholeContent)
        .expect("attached whole-content configuration")
}

fn deterministic() -> Vec<EmbeddingModelConfig> {
    vec![EmbeddingModelConfig::Deterministic]
}

/// The canonical records the attached engines index, in a source of their own.
const RECORDS: [(&str, &str); 3] = [
    ("doc-harbour", "harbour ferry note about the tide and the crossing"),
    ("doc-lantern", "copper lantern on the orchard wall in winter"),
    ("doc-timetable", "ferry timetable for the winter tide"),
];

/// The query both engines answer.
const QUERY: &str = "ferry tide";

/// The canonical content source: a standalone document store in its own file, so the
/// estate under test holds only CorpusKit's derived tables.
fn content_source(scratch: &ScratchDir) -> Arc<dyn CorpusContentSource> {
    let storage = sqlite(&scratch.file("source.sqlite3"), Uuid::new_v4());
    storage.migrate(&CorpusDocumentStore::schema_declaration()).expect("migrate the source store");
    let documents = CorpusDocumentStore::new(storage);
    for (id, text) in RECORDS {
        CorpusContentStore::put(&documents, text, id, NOW).expect("put canonical record");
    }
    Arc::new(documents)
}

/// Migrate the attached estate at `path` through a writable engine, index every record,
/// and return the content IDs that engine recalls for `QUERY`. The engine and its
/// storage are dropped before this returns.
fn index_attached_estate(path: &str, estate: Uuid, source: &Arc<dyn CorpusContentSource>) -> Vec<String> {
    let engine = CorpusContentEngine::open(
        sqlite(path, estate),
        attached_configuration(),
        Arc::clone(source),
        deterministic(),
    )
    .expect("open the writable attached engine");
    for (id, _) in RECORDS {
        engine.index_content(id, NOW).expect("index record");
    }
    let ids: Vec<String> = engine
        .recall(QUERY, 10)
        .expect("writable recall")
        .into_iter()
        .map(|hit| hit.id)
        .collect();
    assert!(!ids.is_empty(), "precondition: the writable engine recalls indexed content");
    ids
}

mod readonly_registration;
mod readonly_behind_profile;
mod latch_errors;
mod legacy_import_queue;
