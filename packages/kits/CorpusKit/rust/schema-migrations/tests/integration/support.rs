#[path = "../../../tests/common/legacy_ledger.rs"]
mod legacy_ledger;
#[path = "../../../tests/common/schema_store.rs"]
mod schema_store;
pub(crate) use legacy_ledger::*;
pub(crate) use schema_store::*;

use crate::scratch::ScratchDir;
use crate::shared_rows_retained_index::open_sqlite;
use corpus_kit::Chunk;
use persistence_kit::{AuditLog, BlobStore, EstateConfiguration, IsolationLevel, RowStore,
    SchemaDeclaration, SchemaKitRenameOutcome, Storage, StorageObserver, StorageResult,
    StorageTransaction, TypedValue};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::collections::BTreeMap;
use std::sync::Arc;
use substrate_types::hlc::HLC;

pub(crate) fn schema_test_storage(tag: &str) -> (ScratchDir, Arc<dyn Storage>) {
    let scratch = ScratchDir::new(tag);
    let storage = open_sqlite(&scratch.file("estate.sqlite3"));
    (scratch, storage)
}

pub(crate) fn legacy_v3(storage: &dyn Storage, populated: bool) {
    storage.migrate(&crate::legacy_corpus_fixture_tests::legacy_bundle_store_v3_declaration()).unwrap();
    if !populated {
        return;
    }
    let rows = storage.row_store();
    for (source, text, physical, hash, root) in [
        ("drawer-legacy-1", "First legacy drawer content preserved verbatim in the chunk lane.", 1, 0xa0, 0xc0),
        ("drawer-legacy-2", "Second legacy drawer content, also copied into chunks.", 2, 0xa1, 0xc1),
    ] {
        rows.insert("chunks", BTreeMap::from([
            ("id".into(), TypedValue::Uuid(Chunk::derive_id(source, 0, text))),
            ("source_id".into(), TypedValue::Text(source.into())),
            ("start_offset".into(), TypedValue::Int(0)),
            ("length".into(), TypedValue::Int(i64::try_from(text.len()).unwrap())),
            ("text".into(), TypedValue::Text(text.into())),
            ("hlc".into(), TypedValue::Hlc(HLC { physical_time: physical, logical_count: 0, node_id: 1 })),
            ("metadata".into(), TypedValue::Json(b"{}".to_vec())),
            ("created_at".into(), TypedValue::Timestamp(1_600_000_000_000)),
            ("ext".into(), TypedValue::Null),
            ("content_hash".into(), TypedValue::Blob(vec![hash; 32])),
        ])).unwrap();
        rows.insert("corpus_metadata", BTreeMap::from([
            ("source_id".into(), TypedValue::Text(source.into())),
            ("merkle_root".into(), TypedValue::Blob(vec![root; 32])),
        ])).unwrap();
    }
}

pub(crate) fn sqlite_columns(conn: &rusqlite::Connection, pragma: &str) -> Vec<String> {
    let mut statement = conn.prepare(pragma).unwrap();
    statement.query_map([], |row| row.get("name")).unwrap().collect::<Result<_, _>>().unwrap()
}

type SqliteSnapshot = BTreeMap<String, Vec<Vec<rusqlite::types::Value>>>;

pub(crate) fn sqlite_rows(conn: &rusqlite::Connection, sql: &str) -> Vec<Vec<rusqlite::types::Value>> {
    let mut statement = conn.prepare(sql).unwrap();
    let count = statement.column_count();
    statement.query_map([], |row| (0..count).map(|i| row.get(i)).collect())
        .unwrap().collect::<Result<_, _>>().unwrap()
}

pub(crate) fn raw_estate_connection(scratch: &ScratchDir, flags: rusqlite::OpenFlags) -> rusqlite::Connection {
    persistence_kit::sqlite_open_v2(scratch.join("estate.sqlite3"), flags)
        .expect("sqlite initialisation refused")
        .expect("open raw connection")
}

pub(crate) fn sqlite_snapshot(scratch: &ScratchDir) -> SqliteSnapshot {
    let conn = raw_estate_connection(scratch, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY);
    let mut snapshot = BTreeMap::new();
    snapshot.insert("schema".into(), sqlite_rows(&conn,
        "SELECT type, name, tbl_name, sql FROM sqlite_master ORDER BY type, name"));
    let tables = sqlite_rows(&conn, "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name");
    for row in tables {
        let rusqlite::types::Value::Text(table) = &row[0] else { panic!("table name is not text") };
        let quoted = table.replace('"', "\"\"");
        snapshot.insert(format!("columns:{table}"), sqlite_rows(&conn, &format!("PRAGMA table_info(\"{quoted}\")")));
        let list = format!("PRAGMA index_list(\"{quoted}\")");
        let indexes = sqlite_columns(&conn, &list);
        snapshot.insert(format!("indexes:{table}"), sqlite_rows(&conn, &list));
        for index in indexes {
            let quoted_index = index.replace('"', "\"\"");
            snapshot.insert(format!("index:{index}"), sqlite_rows(&conn, &format!("PRAGMA index_info(\"{quoted_index}\")")));
        }
        if ["chunks", "corpus_metadata", "removed_sources", "_storagekit_migrations"].contains(&table.as_str()) {
            snapshot.insert(format!("rows:{table}"), sqlite_rows(&conn, &format!("SELECT * FROM \"{quoted}\" ORDER BY rowid")));
        }
    }
    snapshot
}

pub(crate) fn assert_v3_columns_unchanged(scratch: &ScratchDir) {
    let conn = raw_estate_connection(scratch, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY);
    let columns = sqlite_columns(&conn, "PRAGMA table_info(chunks)");
    for name in ["physical_time", "logical_count", "node_id"] {
        assert!(!columns.iter().any(|column| column == name), "unexpected column {name}");
    }
    assert_eq!(sqlite_columns(&conn, "PRAGMA index_info(idx_chunks_hlc)"), ["hlc"]);
}

pub(crate) struct LedgerProbe {
    pub storage: Arc<dyn Storage>,
    pub reads: AtomicUsize,
}

impl Storage for LedgerProbe {
    fn configuration(&self) -> &EstateConfiguration { self.storage.configuration() }
    fn current_schema_version_for(&self, id: &str) -> StorageResult<i32> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.storage.current_schema_version_for(id)
    }
    fn row_store(&self) -> Arc<dyn RowStore> { panic!("unexpected row access") }
    fn blob_store(&self) -> Arc<dyn BlobStore> { panic!("unexpected blob access") }
    fn audit_log(&self) -> Arc<dyn AuditLog> { panic!("unexpected audit access") }
    fn observer(&self) -> Arc<dyn StorageObserver> { panic!("unexpected observer access") }
    fn open(&self, _: &SchemaDeclaration) -> StorageResult<()> { panic!("unexpected open") }
    fn close(&self) -> StorageResult<()> { panic!("unexpected close") }
    fn current_schema_version(&self) -> StorageResult<i32> { panic!("unexpected global version") }
    fn table_exists(&self, _: &str) -> StorageResult<bool> { panic!("unexpected table probe") }
    fn rename_schema_kit(&self, _: &str, _: &str) -> StorageResult<SchemaKitRenameOutcome> {
        panic!("unexpected rename")
    }
    fn migrate(&self, _: &SchemaDeclaration) -> StorageResult<()> { panic!("unexpected migrate") }
    fn transaction(&self, _: IsolationLevel, _: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>)
        -> StorageResult<()> { panic!("unexpected transaction") }
}

pub(crate) fn database_bytes(path: &str) -> Vec<Vec<u8>> {
    [path.to_owned(), format!("{path}-wal")].into_iter().map(|file| {
        match std::fs::read(file) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => panic!("database snapshot: {error}"),
        }
    }).collect()
}
