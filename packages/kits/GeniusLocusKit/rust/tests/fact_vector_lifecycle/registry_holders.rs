// codechi:test rit
// A retired holder whose encoder lanes cannot be read (registry unreadable,
// or no lane known) keeps its rows and its bit 14.
// Past 150 lines: the scripted-registry fake (a full `RowStore` and `Storage` impl) serves only
// these two tests.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use genius_locus_kit::fact_vectors::fact_vector_texts;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::observer::StorageObserver;
use persistence_kit::predicate::{OrderClause, StoragePredicate};
use persistence_kit::row_store::RowStore;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::storage::{
    EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome, Storage, StorageTransaction,
};
use persistence_kit::types::{RowHandle, StorageRow, TypedValue};
use synapsekit::{SpanVectorInput, VectorStore};
use uuid::Uuid;

use super::support::{file, rows, stored_fact, StubEncoder, MODEL_ID, NOW};

/// How a `ScriptedRegistryRowStore` answers `encoder_models` reads: as the
/// store does (`REGISTRY_READ`, the start state, so provisioning seeds and
/// reads the registry as usual), by failing (`REGISTRY_FAIL`), or with no
/// row (`REGISTRY_EMPTY`). Twin of the Swift `RegistryReadSwitch.Mode`.
const REGISTRY_READ: u8 = 0;
const REGISTRY_FAIL: u8 = 1;
const REGISTRY_EMPTY: u8 = 2;

/// A row store that answers `encoder_models` reads as `mode` says and
/// forwards every other call: the encoder registry read
/// (`EncoderModelStore::all`) behind a fact's encoder lanes fails, or names
/// no model. Twin of the Swift `ScriptedRegistryRowStore`.
struct ScriptedRegistryRowStore {
    inner: Arc<dyn RowStore>,
    mode: Arc<AtomicU8>,
}

impl RowStore for ScriptedRegistryRowStore {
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
        if table == "encoder_models" {
            match self.mode.load(Ordering::SeqCst) {
                REGISTRY_FAIL => {
                    return Err(StorageError::BackendUnavailable {
                        reason: "encoder registry unreadable".to_string(),
                    })
                }
                REGISTRY_EMPTY => return Ok(Vec::new()),
                _ => {}
            }
        }
        self.inner.query(table, predicate, order_by, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }
}

/// An estate storage whose row store is a `ScriptedRegistryRowStore`.
/// Provisioned over, it is the storage the coordinator retains for the
/// estate, so the coordinator's own encoder lane read goes through it.
struct ScriptedRegistryStorage {
    inner: Arc<dyn Storage>,
    mode: Arc<AtomicU8>,
}

impl Storage for ScriptedRegistryStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(ScriptedRegistryRowStore { inner: self.inner.row_store(), mode: Arc::clone(&self.mode) })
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
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open_existing(schema)
    }
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.inner.table_exists(name)
    }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<persistence_kit::SchemaLedgerVersion> {
        self.inner.schema_ledger_version_for(kit_id)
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
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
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

/// An estate opened over in-memory storage and registered with the
/// coordinator as retaining a `ScriptedRegistryStorage` over it
/// (`open_estate_directly`, the path that takes the retained storage as an
/// argument), so the coordinator's encoder registry reads go through the
/// returned mode; plus a vector store over the same storage. No encoder is
/// registered and no registry row is seeded.
fn open_scripted_registry() -> (EstateCoordinator, EstateHandle, Arc<VectorStore>, Arc<AtomicU8>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let unwrapped: Arc<dyn Storage> = storage.clone();
    let mode = Arc::new(AtomicU8::new(REGISTRY_READ));
    let scripted: Arc<dyn Storage> =
        Arc::new(ScriptedRegistryStorage { inner: Arc::clone(&unwrapped), mode: Arc::clone(&mode) });
    let drawer_store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(storage, NOW, None).expect("drawer store"));
    let estate = Estate::open(drawer_store, OwnerCredentials::new("owner-fact-vectors")).expect("Estate::open");
    let mut coord = EstateCoordinator::new();
    let h = coord.open_estate_directly(estate, scripted, 1, 10).expect("open_estate_directly");
    let store = Arc::new(VectorStore::open(unwrapped).expect("VectorStore::open"));
    (coord, h, store, mode)
}

/// Write `fact_id`'s two span rows under `MODEL_ID` straight to `store`, as
/// the stub encoder would have: the rows a retired holder keeps.
fn write_stub_rows(coord: &EstateCoordinator, h: &EstateHandle, store: &VectorStore, fact_id: &str) {
    let fact = stored_fact(coord, h, fact_id);
    let spans: Vec<SpanVectorInput> = fact_vector_texts(&fact)
        .iter()
        .enumerate()
        .map(|(index, text)| {
            let (int8, scale) = substrate_kernel::int8_vec::quantize(&StubEncoder::vector(text));
            SpanVectorInput {
                index: index as u32,
                int8,
                scale,
                start_word: 0,
                end_word: text.split_whitespace().count(),
                content_version: fact.source_drawer_id.clone(),
            }
        })
        .collect();
    store.write_span_vectors(fact_id, MODEL_ID, "v1", &spans, NOW).expect("write rows");
}

/// A retired holder whose encoder registry cannot be read keeps its bit 14:
/// the lane read fails, so the delete fails before the bit is touched, and
/// the sweep counts it failed and reclaims it once the registry reads again.
#[test]
fn an_unreadable_registry_leaves_the_holder() {
    let (mut coord, h, store, mode) = open_scripted_registry();
    coord.register_span_encoder(&h, Arc::new(StubEncoder::new()));
    file(&coord, &h, "fact-unread", "alpha project", "the beta team");
    write_stub_rows(&coord, &h, &store, "fact-unread");
    coord.estate_for(&h).unwrap().withdraw_kg_fact("fact-unread", "test", None, NOW).expect("withdraw");
    assert_eq!(rows(&store, "fact-unread", MODEL_ID).len(), 2);

    mode.store(REGISTRY_FAIL, Ordering::SeqCst);
    let batch = coord.run_fact_vector_batch(&h, Some(&StubEncoder::new()), &store, 4, NOW).expect("batch");
    assert_eq!((batch.reclaimed, batch.failed), (0, 1), "the sweep counts the holder failed");
    assert!(stored_fact(&coord, &h, "fact-unread").is_fact_vectors_indexed(), "bit 14 stays set");
    assert_eq!(
        coord.estate_for(&h).unwrap().retired_fact_vector_holders(4, None).unwrap(),
        vec!["fact-unread".to_string()],
        "the sweep still selects it"
    );

    mode.store(REGISTRY_READ, Ordering::SeqCst);
    let retry = coord.run_fact_vector_batch(&h, Some(&StubEncoder::new()), &store, 4, NOW).expect("retry");
    assert_eq!((retry.reclaimed, retry.failed), (1, 0), "a later sweep reclaims it");
    assert!(rows(&store, "fact-unread", MODEL_ID).is_empty());
    assert_eq!(coord.estate_for(&h).unwrap().count_retired_fact_vector_holders().unwrap(), 0);
}

/// A retired holder with rows but no encoder lane known (no encoder
/// registered, a registry read that names no model) keeps its rows and its
/// bit 14: the delete fails on the empty lane list. The rows are written
/// directly, as an encoder that is no longer known would have left them.
#[test]
fn a_laneless_holder_keeps_its_bit() {
    let (coord, h, store, mode) = open_scripted_registry();
    file(&coord, &h, "fact-laneless", "alpha project", "the beta team");
    write_stub_rows(&coord, &h, &store, "fact-laneless");
    coord.estate_for(&h).unwrap().withdraw_kg_fact("fact-laneless", "test", None, NOW).expect("withdraw");
    assert_eq!(coord.estate_for(&h).unwrap().count_retired_fact_vector_holders().unwrap(), 1, "the retire set bit 14");
    mode.store(REGISTRY_EMPTY, Ordering::SeqCst);

    let batch = coord.run_fact_vector_batch(&h, Some(&StubEncoder::new()), &store, 4, NOW).expect("batch");
    assert_eq!((batch.reclaimed, batch.failed), (0, 1), "the sweep counts the holder failed");
    assert_eq!(rows(&store, "fact-laneless", MODEL_ID).len(), 2, "its rows are still there");
    assert!(stored_fact(&coord, &h, "fact-laneless").is_fact_vectors_indexed(), "bit 14 stays set");
    assert_eq!(
        coord.estate_for(&h).unwrap().retired_fact_vector_holders(4, None).unwrap(),
        vec!["fact-laneless".to_string()],
        "the sweep still selects it"
    );
}
