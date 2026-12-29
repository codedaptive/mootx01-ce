use persistence_kit::{
    BackendConfiguration, EstateConfiguration, SchemaDeclaration, SqliteStorage, Storage,
    StorageError, TypedValue,
};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use synapsekit::{SynapseKitError, VectorStore};
use uuid::Uuid;

const GENERATION_INDEX: &str = "idx_vectors_item_model_kind_generation";

fn sqlite_storage(path: &Path) -> Arc<dyn Storage> {
    Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path.to_string_lossy().into_owned(),
                busy_timeout_secs: 5.0,
            },
        ))
        .expect("open sqlite"),
    )
}

fn seed_v6_store(path: &Path, kit_id: &str) {
    let storage = sqlite_storage(path);
    let current = VectorStore::schema_declaration();
    let v6 = SchemaDeclaration {
        kit_id: kit_id.to_string(),
        version: 6,
        tables: current.tables.clone(),
        indices: current.indices.into_iter().filter(|index| index.name != GENERATION_INDEX).collect(),
        migrations: current.migrations.into_iter().filter(|hop| hop.to_version <= 6).collect(),
    };
    storage.open(&v6).expect("seed v6 vector schema");
    let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
    row.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
    row.insert("item_id".into(), TypedValue::Text("item-1".into()));
    row.insert("vector_index".into(), TypedValue::Int(0));
    row.insert("model_id".into(), TypedValue::Text("model-1".into()));
    row.insert("model_version".into(), TypedValue::Text("1".into()));
    row.insert("kind".into(), TypedValue::Int(0));
    row.insert("dim".into(), TypedValue::Int(256));
    row.insert("payload".into(), TypedValue::Blob(vec![0xA5; 32]));
    row.insert("scale".into(), TypedValue::Null);
    row.insert("filed_at".into(), TypedValue::Timestamp(1_756_000_000_000));
    row.insert("ext".into(), TypedValue::Null);
    row.insert("generation".into(), TypedValue::Int(3));
    storage.row_store().insert("vectors", row).expect("insert vector row");
    storage.close().expect("close seed");
}

pub(crate) fn assert_refused_on_open(seed_kit_id: &str, stored_version: i32) {
    let scratch = tempfile::tempdir().expect("scratch dir");
    let path = scratch.path().join("estate.sqlite");
    seed_v6_store(&path, seed_kit_id);
    let before = std::fs::read(&path).expect("read estate before");
    let storage = sqlite_storage(&path);
    let refusal = VectorStore::open_shared(storage.clone()).err();
    assert_eq!(
        refusal,
        Some(SynapseKitError::SchemaStoreFailed(StorageError::FrozenSchemaRequiresMigration {
            kit_id: "SynapseKit".into(),
            stored_version,
            declared_version: 7,
        }))
    );
    storage.close().expect("close");
    drop(storage);
    assert_eq!(std::fs::read(&path).expect("read estate after"), before);
}
