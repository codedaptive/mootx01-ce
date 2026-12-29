// References-for chunking tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup references_for_chunking_tests's child test modules share; one file keeps the helpers they share.
//! references_for_chunking_tests — `CorpusProviderCountsStore::references_for`
//! over lists larger than SQLite binds in one statement.
//!
//! A drain batch hands `references_for` every content id it holds. An import
//! of a 34,585-drawer estate stopped with "too many SQL variables" when the
//! single `content_id IN (...)` statement exceeded SQLite's 32,766-variable
//! ceiling. The InMemory backend has no such ceiling, so these tests run on
//! file-backed SQLite.

use corpus_kit::corpus_provider_counts_store::{
    CorpusProviderCountsStore, PersistedCountsReference,
};
use persistence_kit::{
    AuditLog, BackendConfiguration, BlobStore, EstateConfiguration, IsolationLevel, OrderClause,
    RowHandle, RowStore, SchemaDeclaration, SchemaKitRenameOutcome, SqliteStorage, Storage,
    StorageObserver, StoragePredicate, StorageResult, StorageRow, StorageTransaction, TypedValue,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

use crate::scratch;
use scratch::ScratchDir;

const MODEL_ID: &str = "random-indexing-v1";
const MODEL_VERSION: &str = "1.1.0";
const OTHER_VERSION: &str = "9.9.9";

fn content_id(i: usize) -> String {
    format!("content-{i:06}")
}

fn reference(version: &str, i: usize) -> PersistedCountsReference {
    PersistedCountsReference {
        model_id: MODEL_ID.to_string(),
        model_version: version.to_string(),
        content_id: content_id(i),
        revision: i as i64,
        digest: format!("digest-{i}"),
        updated_at_millis: 1_755_500_000_000,
        flags: 0,
        growth_term_digests: Vec::new(),
    }
}

/// A file-backed storage holding a `MODEL_VERSION` reference for each index in
/// `stored` and one reference for `OTHER_VERSION` (to show the generation filter
/// holds across chunks). The returned guard owns the estate's scratch directory.
fn seeded_storage_at(stored: &[usize]) -> (Arc<dyn Storage>, ScratchDir) {
    let scratch = ScratchDir::new("refs");
    let path = scratch.file("estate.sqlite3");
    let storage: Arc<dyn Storage> = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
        ))
        .expect("open sqlite"),
    );
    storage
        .migrate(&CorpusProviderCountsStore::schema_declaration())
        .expect("migrate counts schema");
    let store = CorpusProviderCountsStore::new(storage.clone());
    // One transaction keeps fixture writes from paying one commit per reference.
    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            let rows = txn.row_store();
            for &i in stored {
                store
                    .upsert_reference_into(&reference(MODEL_VERSION, i), &rows)
                    .map_err(|e| persistence_kit::StorageError::BackendError { underlying: e.to_string() })?;
            }
            store
                .upsert_reference_into(&reference(OTHER_VERSION, 0), &rows)
                .map_err(|e| persistence_kit::StorageError::BackendError { underlying: e.to_string() })?;
            Ok(())
        })
        .expect("seed references");
    (storage, scratch)
}

/// More ids than one statement may bind (SQLite's 32,766-variable ceiling).
const VARIABLE_CEILING_IDS: usize = 33_000;

/// The counts store over `seeded_storage_at(stored)`, read through the production lookup.
fn seeded_store_at(stored: &[usize]) -> (CorpusProviderCountsStore, ScratchDir) {
    let (storage, scratch) = seeded_storage_at(stored);
    (CorpusProviderCountsStore::new(storage), scratch)
}

/// About 100 indices spread over 0..`count`: every `count / 100`th, then the last.
/// The stride is below `IN_LIST_CHUNK_SIZE` (900) for both lookups here, so every
/// batch of the lookup carries stored ids. The middle entry is `count / 2`.
fn sparse_subset(count: usize) -> Vec<usize> {
    (0..count).step_by(count / 100).chain([count - 1]).collect()
}

/// Looks up ids 0..`count`, of which only `stored` hold a reference: every stored
/// reference comes back, and no other id does. The spot checks read the first,
/// middle and last stored ids (0, `count / 2` and `count - 1`).
fn lookup(store: &CorpusProviderCountsStore, count: usize, stored: &[usize]) {
    let ids: Vec<String> = (0..count).map(content_id).collect();
    let id_refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let found = store
        .references_for(MODEL_ID, MODEL_VERSION, &id_refs)
        .expect("references_for must not fail on a long id list");
    assert_eq!(found.len(), stored.len(), "every stored reference is returned for {count} ids");
    assert_eq!(
        found.keys().cloned().collect::<BTreeSet<String>>(),
        stored.iter().map(|&i| content_id(i)).collect::<BTreeSet<String>>(),
        "exactly the stored ids come back"
    );
    for i in [stored[0], stored[stored.len() / 2], stored[stored.len() - 1]] {
        let r = &found[&content_id(i)];
        assert_eq!(r.revision, i as i64);
        assert_eq!(r.model_version, MODEL_VERSION, "the generation filter holds in every chunk");
    }
}

const REFERENCES_TABLE: &str = "corpus_provider_count_references";

/// A file-backed storage holding references 0..`stored` for `MODEL_VERSION`; see `seeded_storage_at`.
fn seeded_storage(stored: usize) -> (Arc<dyn Storage>, ScratchDir) {
    let all: Vec<usize> = (0..stored).collect();
    seeded_storage_at(&all)
}

/// The counts store over `seeded_storage(stored)`, read through the production lookup.
fn seeded_store(stored: usize) -> (CorpusProviderCountsStore, ScratchDir) {
    let (storage, scratch) = seeded_storage(stored);
    (CorpusProviderCountsStore::new(storage), scratch)
}

// ── Statement trace ─────────────────────────────────────────────────────────

/// The `content_id IN (...)` statements `references_for` sent to the row store,
/// in the order sent, each as its list of bound ids. The returned map cannot
/// show this: it is keyed by content id, so a repeated id returns one entry
/// however many statements carried it. The statements are the only place a
/// repeat that survives de-duplication is visible.
#[derive(Default)]
struct InListTrace {
    statements: Mutex<Vec<Vec<String>>>,
}

impl InListTrace {
    fn record(&self, table: &str, predicate: Option<&StoragePredicate>) {
        if table != REFERENCES_TABLE {
            return;
        }
        if let Some(predicate) = predicate {
            let mut found = Vec::new();
            collect_content_id_lists(predicate, &mut found);
            self.statements.lock().unwrap().extend(found);
        }
    }

    fn statements(&self) -> Vec<Vec<String>> {
        self.statements.lock().unwrap().clone()
    }
}

/// Walks the predicate the lookup builds (`And([generation, In(content_id, chunk)])`)
/// and collects the bound ids of every `content_id IN` list.
fn collect_content_id_lists(predicate: &StoragePredicate, found: &mut Vec<Vec<String>>) {
    match predicate {
        StoragePredicate::And(parts) | StoragePredicate::Or(parts) => {
            for part in parts {
                collect_content_id_lists(part, found);
            }
        }
        StoragePredicate::Not(inner) => collect_content_id_lists(inner, found),
        StoragePredicate::In(column, values)
            if column.table == REFERENCES_TABLE && column.name == "content_id" =>
        {
            found.push(
                values
                    .iter()
                    .map(|value| match value {
                        TypedValue::Text(id) => id.clone(),
                        other => panic!("content_id bound as {other:?}"),
                    })
                    .collect(),
            );
        }
        _ => {}
    }
}

// ── Interception ────────────────────────────────────────────────────────────

/// Forwards every call to the real row store. Each `query` is recorded in the
/// trace before it is forwarded unchanged, so the store behaves exactly as in
/// production and only the statements are observed.
struct TracingRowStore {
    inner: Arc<dyn RowStore>,
    trace: Arc<InListTrace>,
}

impl RowStore for TracingRowStore {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert(table, values)
    }
    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.inner.upsert(table, values, conflict_columns)
    }
    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(table, predicate)
    }
    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.trace.record(table, predicate);
        self.inner.query(table, predicate, order_by, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }
}

/// Hands out a `TracingRowStore` as its row store and forwards every other call
/// to the storage it wraps. Shared by `Arc`, so every row store it hands out
/// writes into the same trace.
struct TracingStorage {
    inner: Arc<dyn Storage>,
    trace: Arc<InListTrace>,
}

impl Storage for TracingStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(TracingRowStore {
            inner: self.inner.row_store(),
            trace: Arc::clone(&self.trace),
        })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.inner.audit_log()
    }
    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.inner.observer()
    }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open(schema)
    }
    fn close(&self) -> StorageResult<()> {
        self.inner.close()
    }
    fn current_schema_version(&self) -> StorageResult<i32> {
        self.inner.current_schema_version()
    }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }
    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.migrate(schema)
    }
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
}

mod large_id_lists;
mod lookups;
