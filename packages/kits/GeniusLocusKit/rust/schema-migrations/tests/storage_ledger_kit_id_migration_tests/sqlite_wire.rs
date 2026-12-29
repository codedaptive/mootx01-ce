// codechi:test rit
use crate::scratch;

use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{StorageLedgerKitIdMigrationExt, STORAGE_LEDGER_KIT_ID_RENAMES};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{SchemaDeclaration, Storage, StorageError};

use super::support::NOW;

// ---------------------------------------------------------------------------
// §8 The renamed store opens the migrated estate without replaying
// ---------------------------------------------------------------------------

/// What the renamed store's open leaves behind on the fixture estate.
#[derive(Debug, PartialEq, Eq)]
struct VectorState {
    rows: usize,
    generation: i64,
    new_version: i32,
    old_version: i32,
}

fn sqlite_vector_state_after_wire(migrate_first: bool) -> Result<VectorState, StorageError> {
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
    use persistence_kit::TypedValue;
    use std::collections::BTreeMap;

    let pairs = STORAGE_LEDGER_KIT_ID_RENAMES;
    // The estate's directory goes when the test ends, pass or panic.
    let dir = scratch::ScratchDir::new("mig15");
    let path = dir.join("estate.sqlite");
    let store = Arc::new(
        SqliteDrawerStore::from_path(&path.to_string_lossy(), NOW, None, 5.0)
            .expect("SqliteDrawerStore::from_path"),
    );
    let storage: Arc<dyn Storage> = store.storage().expect("storage");

    // The current vector layout, recorded under the pre-rename id.
    let current = synapsekit::VectorStore::schema_declaration();
    let legacy = SchemaDeclaration {
        kit_id: pairs.vector_store.from.to_string(),
        ..current.clone()
    };
    storage.migrate(&legacy).expect("legacy vector schema");
    let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
    row.insert("id".into(), TypedValue::Uuid(uuid::Uuid::new_v4()));
    row.insert("item_id".into(), TypedValue::Text("item-1".into()));
    row.insert("vector_index".into(), TypedValue::Int(0));
    row.insert("model_id".into(), TypedValue::Text("model-1".into()));
    row.insert("model_version".into(), TypedValue::Text("1".into()));
    row.insert("kind".into(), TypedValue::Int(0));
    row.insert("dim".into(), TypedValue::Int(4));
    row.insert("payload".into(), TypedValue::Blob(vec![0, 1, 2, 3]));
    row.insert("scale".into(), TypedValue::Null);
    row.insert("filed_at".into(), TypedValue::Timestamp(NOW));
    row.insert("ext".into(), TypedValue::Null);
    row.insert("generation".into(), TypedValue::Int(3));
    storage.row_store().insert("vectors", row).expect("insert vector row");
    EstateFormatStore::new(Arc::clone(&storage))
        .stamp(EstateFormatVersion::V1_4, NOW)
        .expect("stamp v1_4");

    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(
            Arc::clone(&store) as Arc<dyn DrawerStore>,
            OwnerCredentials::new("mig15-sqlite-owner"),
            0,
            100,
        )
        .expect("EstateCoordinator::open");
    if migrate_first {
        coord
            .run_storage_ledger_kit_id_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
            .expect("capsule");
    }
    storage.open(&current)?;
    let vectors = storage
        .row_store()
        .query("vectors", None, &[], None, None)
        .expect("query vectors");
    let generation = match vectors.first().and_then(|r| r.values.get("generation")) {
        Some(TypedValue::Int(v)) => *v,
        _ => -1,
    };
    Ok(VectorState {
        rows: vectors.len(),
        generation,
        new_version: storage
            .current_schema_version_for(pairs.vector_store.to)
            .expect("ledger version (new id)"),
        old_version: storage
            .current_schema_version_for(pairs.vector_store.from)
            .expect("ledger version (old id)"),
    })
}

#[test]
fn renamed_store_opens_migrated_sqlite_estate_without_replaying_its_ladder() {
    let declared_version = synapsekit::VectorStore::schema_declaration().version;
    let migrated = sqlite_vector_state_after_wire(true).expect("open after the capsule");
    assert_eq!(
        migrated,
        VectorState { rows: 1, generation: 3, new_version: declared_version, old_version: 0 },
        "after the capsule the renamed store finds its row and runs nothing"
    );
    assert_eq!(
        sqlite_vector_state_after_wire(false),
        Err(StorageError::FrozenSchemaRequiresMigration {
            kit_id: "SynapseKit".into(),
            stored_version: 0,
            declared_version,
        }),
    );
}
