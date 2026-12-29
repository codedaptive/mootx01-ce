// codechi:test rit
//! The binding-protocol probe, `FactDerivationBindingStore::has_protocol_schema`,
//! reads the backend catalog for `fact_derivation_bindings` when the per-kit
//! ledger is 0, and returns a failed lookup rather than reading it as "no
//! protocol" (settled S-205 item 5: a read never stands in for a declaration).
//!
//! B3: a table installed under another kit's namespace (composite hydration)
//!     makes the probe true with the `LocusKitFactDerivations` ledger at 0.
//! B4: a failing `table_exists` is the probe's answer.
//!
//! B1 and B2, the side declarations attached on a DrawerStore open, need a
//! DrawerStore over an arbitrary `Storage`, which only the crate's own test
//! build exposes; they are the inline tests of `src/fact_derivation_binding/side_declaration_attach_tests.rs`.

use std::sync::Arc;

use crate::scratch::ScratchDir;
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::*;
use uuid::Uuid;

fn sqlite_at(path: &str) -> Arc<dyn Storage> {
    Arc::new(SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    )).expect("open sqlite storage"))
}

fn in_memory() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)))
}

/// A storage that forwards everything to `inner` except `table_exists`,
/// which it answers with a backend error.
struct FailingCatalog { inner: Arc<dyn Storage> }

impl Storage for FailingCatalog {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(schema) }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.inner.database_has_user_tables() }
    fn table_exists(&self, _name: &str) -> StorageResult<bool> {
        Err(StorageError::BackendError { underlying: "catalog unreachable".into() })
    }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> { self.inner.current_schema_version_for(kit_id) }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old, new) }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
}

/// The binding table under a composite-like kit namespace, so the per-kit
/// ledger for `LocusKitFactDerivations` stays at 0.
fn composite_bindings_schema() -> SchemaDeclaration {
    let bindings = FactDerivationBindingStore::schema_declaration().tables.remove(0);
    SchemaDeclaration::new("TestComposite", 1, vec![bindings])
}

/// B3: on SQLite and InMemory, the table installed under another kit makes
/// the probe true.
#[test]
fn a_binding_table_under_another_namespace_is_the_protocol() {
    let dir = ScratchDir::new("declared-side-schemas");
    for (name, storage) in [("sqlite", sqlite_at(&dir.file("composite.sqlite"))), ("inmemory", in_memory())] {
        storage.open(&composite_bindings_schema()).expect("open composite");
        assert_eq!(storage.current_schema_version_for("LocusKitFactDerivations").unwrap(), 0, "{name}");
        assert!(FactDerivationBindingStore::has_protocol_schema(storage.as_ref()).expect("probe"), "{name}");
    }
}

/// B4: a catalog failure is the probe's answer, not "no protocol".
#[test]
fn a_failing_table_lookup_is_returned_by_the_probe() {
    let base = in_memory();
    base.open(&SchemaDeclaration::new("unrelated", 1, vec![TableDeclaration::new(
        "items", vec![ColumnDeclaration::text("id")], vec!["id".to_string()])])).unwrap();
    let failing = FailingCatalog { inner: base };
    match FactDerivationBindingStore::has_protocol_schema(&failing) {
        Err(error) => assert!(format!("{error:?}").contains("catalog unreachable"), "{error:?}"),
        Ok(answer) => panic!("expected the table_exists error, got Ok({answer})"),
    }
}
