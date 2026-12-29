// The unit program and the schema-migrations integration program each use a part of this file.
#![allow(dead_code)]

use std::sync::Arc;
use corpus_kit::{attached_component_declarations, attached_declaration, standalone_component_declarations,
    standalone_declaration, Corpus, CorpusContentConfiguration, CorpusContentEngine, CorpusContentSource,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusKitError, CorpusOperatingMode, EmbeddingModelConfig};
use persistence_kit::{inmemory::InMemoryStorage, SchemaDeclaration, Storage};
use uuid::Uuid;
use crate::scratch::ScratchDir;
use crate::shared_rows_retained_index::open_sqlite as sqlite;

const CORPUS_LEDGER: [(&str, i64); 9] = [
    ("CorpusKit", 5),
    ("CorpusKitBasis", 5),
    ("CorpusKitCounts", 4),
    ("CorpusKitErasures", 1),
    ("CorpusKitRemovedSources", 1),
    ("CorpusKitSyncEngineState", 1),
    ("InvertedIndexStore", 1),
    ("SynapseKit", 7),
    ("persistence-kit-layout", 1),
];

pub(crate) type Snapshot = (Vec<(String, i64)>, Vec<(String, String)>);

pub(crate) fn raw(path: &str) -> rusqlite::Connection {
    persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("sqlite initialisation refused")
        .expect("raw connection")
}

pub(crate) fn snapshot(path: &str) -> Snapshot {
    let connection = raw(path);
    let mut ledger = connection
        .prepare("SELECT kit_id, version FROM _storagekit_migrations ORDER BY kit_id")
        .expect("ledger query");
    let ledger = ledger
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("ledger rows")
        .map(|row| row.expect("ledger row"))
        .collect();
    let mut schema = connection
        .prepare("SELECT name, COALESCE(sql, '') FROM sqlite_master ORDER BY name")
        .expect("schema query");
    let schema = schema
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("schema rows")
        .map(|row| row.expect("schema row"))
        .collect();
    (ledger, schema)
}

pub(crate) fn corpus_ledger(path: &str) -> Vec<(String, i64)> {
    snapshot(path).0
}

pub(crate) fn expected_corpus_ledger() -> Vec<(String, i64)> {
    CORPUS_LEDGER.iter().map(|(kit, version)| (kit.to_string(), *version)).collect()
}

pub(crate) fn open_corpus(path: &str) -> Result<Corpus, CorpusKitError> {
    Corpus::open_many(sqlite(path), vec![EmbeddingModelConfig::Deterministic])
}

pub(crate) fn open_attached(path: &str) -> Result<CorpusContentEngine, CorpusKitError> {
    let source_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    source_storage.migrate(&CorpusDocumentStore::schema_declaration()).expect("source schema");
    let source = Arc::new(CorpusDocumentStore::new(source_storage)) as Arc<dyn CorpusContentSource>;
    let configuration =
        CorpusContentConfiguration::new(CorpusOperatingMode::Attached, CorpusIndexUnitPolicy::WholeContent)
            .expect("configuration");
    CorpusContentEngine::open(sqlite(path), configuration, source, vec![EmbeddingModelConfig::Deterministic])
}

pub(crate) fn open_standalone(path: &str) -> Result<CorpusContentEngine, CorpusKitError> {
    CorpusContentEngine::standalone_on(sqlite(path), vec![EmbeddingModelConfig::Deterministic])
}

pub(crate) fn current_store<T>(scratch: &ScratchDir, open: impl Fn(&str) -> Result<T, CorpusKitError>) -> String {
    let path = scratch.file("estate.sqlite3");
    drop(open(&path).expect("fresh open"));
    path
}

pub(crate) fn current_corpus_store(scratch: &ScratchDir) -> String {
    current_store(scratch, open_corpus)
}

/// Create the attached profile: each component in order, then the profile.
pub fn migrate_attached_profile(storage: &dyn Storage) {
    migrate_each(storage, attached_component_declarations());
    migrate_each(storage, vec![attached_declaration()]);
}

/// Create the standalone profile: each component in order, then the passage ranges when the build
/// has them and `passage_indexing` is on, then the profile.
pub fn migrate_standalone_profile(storage: &dyn Storage, passage_indexing: bool) {
    migrate_each(storage, standalone_component_declarations());
    if passage_indexing {
        #[cfg(feature = "standalone-passages")]
        migrate_each(storage, vec![corpus_kit::CorpusPassagesStore::schema_declaration()]);
    }
    migrate_each(storage, vec![standalone_declaration()]);
}

fn migrate_each(storage: &dyn Storage, declarations: Vec<SchemaDeclaration>) {
    for declaration in declarations {
        storage
            .migrate(&declaration)
            .unwrap_or_else(|e| panic!("migrate {}: {e:?}", declaration.kit_id));
    }
}

/// The attached profile holding every component's tables and indices under its own kit ID at
/// version 17: a store created from it has a profile row and no component rows.
pub fn pre_split_attached_declaration() -> SchemaDeclaration {
    let components = attached_component_declarations();
    let tables = components.iter().flat_map(|c| c.tables.clone()).collect();
    let indices = components.into_iter().flat_map(|c| c.indices).collect();
    SchemaDeclaration::new("CorpusKitAttached", 17, tables).with_indices(indices)
}

pub(crate) fn run_sql(path: &str, sql: &str) {
    assert_eq!(raw(path).execute(sql, []).expect(sql), 1, "{sql}");
}
