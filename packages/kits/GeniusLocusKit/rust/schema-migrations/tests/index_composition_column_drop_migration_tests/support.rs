//! Shared setup for the 1.5 -> 1.6 column-drop tests: the v3 checkpoint layout, a seeded
//! estate, and the readers and row check the tests share.

use std::collections::BTreeMap;
use std::sync::Arc;

use corpus_kit::index_state_store::CorpusIndexStateStore;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{
    ColumnDeclaration, SchemaDeclaration, Storage, StorageRow, TableDeclaration, TypedValue,
};

pub(super) const NOW: i64 = 1_756_000_000_000; // millis
pub(super) const POLICY: &str = "lex=original;dense=original";

fn checkpoint_kit_id() -> String {
    CorpusIndexStateStore::schema_declaration().kit_id
}

/// The v3 checkpoint layout: the current declaration's tables plus the
/// retired column, recorded under `kit_id` at version 3 with no migrations,
/// exactly what a populated estate carries before the capsule runs.
fn legacy_checkpoint_declaration(kit_id: &str) -> SchemaDeclaration {
    let current = CorpusIndexStateStore::schema_declaration();
    let tables: Vec<TableDeclaration> = current
        .tables
        .iter()
        .map(|table| {
            if table.name != "corpus_index_state" {
                return table.clone();
            }
            let mut columns = table.columns.clone();
            columns.push(
                ColumnDeclaration::text("composition_policy")
                    .with_default(TypedValue::Text(String::new())),
            );
            TableDeclaration::new(&table.name, columns, table.primary_key.clone())
        })
        .collect();
    SchemaDeclaration::new(kit_id, 3, tables)
}

/// One checkpoint row carrying a policy id in the retired column.
fn insert_legacy_checkpoint(storage: &Arc<dyn Storage>) {
    let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
    row.insert("content_id".into(), TypedValue::Text("content-1".into()));
    row.insert("revision".into(), TypedValue::Int(2));
    row.insert("digest".into(), TypedValue::Text("digest-1".into()));
    row.insert("index_version".into(), TypedValue::Int(7));
    row.insert("applied_cursor".into(), TypedValue::Null);
    row.insert("updated_at".into(), TypedValue::Timestamp(NOW));
    // Bit 0 (removed) stays clear: the row is live, so the chain's
    // 1.17 -> 1.18 tombstone hop leaves it as written.
    row.insert("operational_bitmap".into(), TypedValue::Bitmap(2));
    row.insert("composition_policy".into(), TypedValue::Text(POLICY.into()));
    storage
        .row_store()
        .insert("corpus_index_state", row)
        .expect("insert legacy checkpoint row");
}

/// The one checkpoint row, as the row store reads it back.
pub(super) fn checkpoint_row(storage: &Arc<dyn Storage>) -> StorageRow {
    let rows = storage
        .row_store()
        .query("corpus_index_state", None, &[], None, None)
        .expect("query corpus_index_state");
    assert_eq!(rows.len(), 1, "exactly one checkpoint row");
    rows.into_iter().next().unwrap()
}

/// Prepare `storage` as a populated estate: the v3 checkpoint table with one
/// row, recorded under CorpusKitIndexState when `with_ledger_row`, or under a
/// composite-style id otherwise (no CorpusKitIndexState row).
pub(super) fn seed_checkpoint_table(storage: &Arc<dyn Storage>, with_ledger_row: bool) {
    let kit_id = if with_ledger_row {
        checkpoint_kit_id()
    } else {
        "CompositeFixture".to_string()
    };
    storage
        .migrate(&legacy_checkpoint_declaration(&kit_id))
        .expect("legacy checkpoint schema");
    insert_legacy_checkpoint(storage);
}

/// Open an in-memory estate stamped at `stamp_version`, carrying the v3
/// checkpoint table and one row.
pub(super) fn make_estate(
    stamp_version: EstateFormatVersion,
    with_ledger_row: bool,
) -> (
    EstateCoordinator,
    genius_locus_kit::handle::EstateHandle,
    Arc<dyn Storage>,
) {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let storage: Arc<dyn Storage> = store
        .storage()
        .expect("InMemoryDrawerStore exposes storage");
    seed_checkpoint_table(&storage, with_ledger_row);
    EstateFormatStore::new(Arc::clone(&storage))
        .stamp(stamp_version, NOW)
        .expect("stamp estate format");
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(
            Arc::clone(&store) as Arc<dyn DrawerStore>,
            OwnerCredentials::new("mig16-test-owner"),
            0,
            100,
        )
        .expect("EstateCoordinator::open");
    (coord, handle, storage)
}

pub(super) fn read_stamp(storage: &Arc<dyn Storage>) -> EstateFormatVersion {
    EstateFormatStore::new(Arc::clone(storage))
        .read_if_present()
        .expect("read format version")
        .expect("version must be set")
}

pub(super) fn ledger_version(storage: &Arc<dyn Storage>) -> i32 {
    storage
        .current_schema_version_for(&checkpoint_kit_id())
        .expect("read ledger version")
}

pub(super) fn assert_row_intact_without_column(row: &StorageRow) {
    assert!(row.get("composition_policy").is_none(), "column must be gone: {row:?}");
    assert_eq!(row.get("content_id"), Some(&TypedValue::Text("content-1".into())));
    assert_eq!(row.get("revision"), Some(&TypedValue::Int(2)));
    assert_eq!(row.get("digest"), Some(&TypedValue::Text("digest-1".into())));
    assert_eq!(row.get("index_version"), Some(&TypedValue::Int(7)));
    assert_eq!(row.get("operational_bitmap"), Some(&TypedValue::Bitmap(2)));
}
