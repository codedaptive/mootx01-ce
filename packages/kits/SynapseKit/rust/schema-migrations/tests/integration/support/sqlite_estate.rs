use persistence_kit::{
    BackendConfiguration, EstateConfiguration, SchemaDeclaration, SqliteStorage, Storage,
    TypedValue,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use synapse_kit_schema_migrations::SynapseKitDeclarationUpgrade;
use synapsekit::{VectorRepresentationClaims, VectorStore};
use tempfile::TempDir;
use uuid::Uuid;

pub(crate) const GENERATION_INDEX: &str = "idx_vectors_item_model_kind_generation";

pub(crate) struct UpgradeEstate {
    _scratch: TempDir,
    pub(crate) path: PathBuf,
}

impl UpgradeEstate {
    pub(crate) fn new() -> UpgradeEstate {
        let scratch = tempfile::tempdir().expect("scratch dir");
        let path = scratch.path().join("estate.sqlite");
        UpgradeEstate { _scratch: scratch, path }
    }

    pub(crate) fn storage(&self) -> SqliteStorage {
        SqliteStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: self.path.to_string_lossy().into_owned(),
                busy_timeout_secs: 5.0,
            },
        ))
        .expect("open sqlite")
    }

    pub(crate) fn seed(&self, kit_id: &str, version: i32) -> SqliteStorage {
        let storage = self.storage();
        let vectors = VectorStore::schema_declaration();
        let claims = VectorRepresentationClaims::schema_declaration();
        storage
            .open(&SchemaDeclaration {
                kit_id: kit_id.to_string(),
                version,
                tables: vectors.tables,
                indices: vectors
                    .indices
                    .into_iter()
                    .filter(|index| version == 7 || index.name != GENERATION_INDEX)
                    .collect(),
                migrations: vectors.migrations.into_iter().filter(|hop| hop.to_version <= version).collect(),
            })
            .expect("seed vector schema");
        storage
            .open(&SchemaDeclaration {
                kit_id: format!("{kit_id}Claims"),
                version: 1,
                ..claims
            })
            .expect("seed claims schema");
        storage.row_store().insert("vectors", vector_row()).expect("insert vector row");
        storage
    }
}

fn vector_row() -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
        ("item_id".to_string(), TypedValue::Text("item-1".into())),
        ("vector_index".to_string(), TypedValue::Int(0)),
        ("model_id".to_string(), TypedValue::Text("model-1".into())),
        ("model_version".to_string(), TypedValue::Text("1".into())),
        ("kind".to_string(), TypedValue::Int(0)),
        ("dim".to_string(), TypedValue::Int(256)),
        ("payload".to_string(), TypedValue::Blob(vec![0xA5; 32])),
        ("scale".to_string(), TypedValue::Null),
        ("filed_at".to_string(), TypedValue::Timestamp(1_756_000_000_000)),
        ("ext".to_string(), TypedValue::Null),
        ("generation".to_string(), TypedValue::Int(3)),
    ])
}

pub(crate) fn declaration(kit_id: &str, stored_version: i32, reached_version: i32) -> SynapseKitDeclarationUpgrade {
    SynapseKitDeclarationUpgrade { kit_id: kit_id.into(), stored_version, reached_version }
}

pub(crate) fn versions(entries: [(&'static str, i32); 4]) -> BTreeMap<&'static str, i32> {
    BTreeMap::from(entries)
}

pub(crate) fn ledger(storage: &SqliteStorage) -> BTreeMap<&'static str, i32> {
    ["SynapseKit", "VectorKit", "SynapseKitClaims", "VectorKitClaims"]
        .into_iter()
        .map(|kit_id| (kit_id, storage.current_schema_version_for(kit_id).expect("ledger version")))
        .collect()
}

pub(crate) fn has_generation_index(storage: &SqliteStorage) -> bool {
    storage
        .row_store()
        .query("sqlite_master", None, &[], None, None)
        .expect("read sqlite_master")
        .iter()
        .any(|row| {
            row.get("type") == Some(&TypedValue::Text("index".into()))
                && row.get("name") == Some(&TypedValue::Text(GENERATION_INDEX.into()))
        })
}

pub(crate) fn assert_generation_three(storage: &SqliteStorage) {
    let rows = storage
        .row_store()
        .query("vectors", None, &[], None, None)
        .expect("query vectors");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("generation"), Some(&TypedValue::Int(3)));
}
