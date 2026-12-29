// codechi:test rit

use corpus_kit::{
    CorpusContentConfiguration,
    CorpusIndexUnitPolicy, CorpusOperatingMode,
};
use persistence_kit::{
    BackendConfiguration, EstateConfiguration, SchemaDeclaration, SqliteStorage, Storage,
    TypedValue,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use synapsekit::{VectorRepresentationClaims, VectorStore};
use uuid::Uuid;

const NOW: i64 = 1_756_000_000_000;

pub(crate) struct TempDir(PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn seed_ledger(storage: &dyn Storage, kit_id: &str, version: i32) {
    storage
        .migrate(&SchemaDeclaration::new(kit_id, version, vec![]))
        .expect("seed ledger row");
}

pub(crate) fn version(storage: &dyn Storage, kit_id: &str) -> i32 {
    storage
        .current_schema_version_for(kit_id)
        .expect("ledger version")
}

pub(crate) fn vector_state(storage: &dyn Storage) -> (usize, i64) {
    let vectors = storage
        .row_store()
        .query("vectors", None, &[], None, None)
        .expect("query vectors");
    let generation = match vectors.first().and_then(|r| r.get("generation")) {
        Some(TypedValue::Int(v)) => *v,
        _ => -1,
    };
    (vectors.len(), generation)
}

pub(crate) fn legacy_sqlite_estate() -> (Arc<dyn Storage>, TempDir) {
    let dir = std::env::temp_dir().join(format!("corpuskit-ledger-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("estate.sqlite").to_string_lossy().into_owned();
    let storage: Arc<dyn Storage> = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path,
                busy_timeout_secs: 5.0,
            },
        ))
        .expect("open sqlite"),
    );

    let current = VectorStore::schema_declaration();
    let legacy = SchemaDeclaration {
        kit_id: VectorStore::FORMER_KIT_IDS[0].to_string(),
        ..current.clone()
    };
    storage.migrate(&legacy).expect("legacy vector schema");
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
    row.insert("filed_at".into(), TypedValue::Timestamp(NOW));
    row.insert("ext".into(), TypedValue::Null);
    row.insert("generation".into(), TypedValue::Int(3));
    storage
        .row_store()
        .insert("vectors", row)
        .expect("insert vector row");

    let claims = VectorRepresentationClaims::schema_declaration();
    let legacy_claims = SchemaDeclaration {
        kit_id: VectorRepresentationClaims::FORMER_KIT_IDS[0].to_string(),
        ..claims
    };
    storage.migrate(&legacy_claims).expect("legacy claims schema");
    (storage, TempDir(dir))
}

pub(crate) fn conflicted_sqlite_estate() -> (Arc<dyn Storage>, TempDir) {
    let (storage, dir) = legacy_sqlite_estate();
    seed_ledger(
        storage.as_ref(),
        VectorStore::KIT_ID,
        VectorStore::schema_declaration().version,
    );
    seed_ledger(
        storage.as_ref(),
        VectorRepresentationClaims::KIT_ID,
        VectorRepresentationClaims::schema_declaration().version,
    );
    (storage, dir)
}

pub(crate) fn standalone_config() -> CorpusContentConfiguration {
    CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("configuration")
}
