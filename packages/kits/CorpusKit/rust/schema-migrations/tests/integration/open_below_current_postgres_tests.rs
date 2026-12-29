use crate::upgrade_support::upgrade;
use corpus_kit_schema_migrations::CorpusSchemaUpgradeError;
use std::collections::BTreeMap;
use std::sync::Arc;

use corpus_kit::{Corpus, CorpusKitError, EmbeddingModelConfig};
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage, TypedValue};
use substrate_types::hlc::HLC;
use uuid::Uuid;

fn populated_v3() -> Arc<dyn Storage> {
    let url = std::env::var("PERSISTENCEKIT_PG_URL")
        .expect("PERSISTENCEKIT_PG_URL must name a scratch PostgreSQL server");
    let storage: Arc<dyn Storage> = Arc::new(
        PostgresStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Postgresql {
                connection_string: url,
                pool_size: 1,
                connection_timeout_secs: 5.0,
                idle_timeout_secs: 30.0,
            },
        )).expect("connect postgres"),
    );
    storage.migrate(&crate::legacy_corpus_fixture_tests::legacy_bundle_store_v3_declaration())
        .expect("create v3 schema");
    storage.row_store().insert("chunks", BTreeMap::from([
        ("id".into(), TypedValue::Uuid(Uuid::new_v4())),
        ("source_id".into(), TypedValue::Text("legacy-source".into())),
        ("start_offset".into(), TypedValue::Int(0)),
        ("length".into(), TypedValue::Int(6)),
        ("text".into(), TypedValue::Text("legacy".into())),
        ("hlc".into(), TypedValue::Hlc(HLC { physical_time: 1, logical_count: 0, node_id: 1 })),
        ("metadata".into(), TypedValue::Json(b"{}".to_vec())),
        ("created_at".into(), TypedValue::Timestamp(1_600_000_000_000)),
        ("ext".into(), TypedValue::Null),
        ("content_hash".into(), TypedValue::Blob(vec![0xa0; 32])),
    ])).expect("insert legacy chunk");
    storage
}

fn assert_v3_unchanged(storage: &dyn Storage) {
    assert_eq!(storage.current_schema_version_for("CorpusKit").unwrap(), 3);
    assert_eq!(storage.row_store().count("chunks", None).unwrap(), 1);
}

#[test]
#[ignore = "needs PERSISTENCEKIT_PG_URL"]
fn corpus_open_refuses_populated_v3_postgres_without_writes() {
    let storage = populated_v3();
    let result = Corpus::open_many(Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic]);
    assert!(matches!(result, Err(CorpusKitError::MigrationRequired { stored: 3, required: 5 })));
    assert_v3_unchanged(storage.as_ref());
}

#[test]
#[ignore = "needs PERSISTENCEKIT_PG_URL"]
fn corpus_migrate_refuses_populated_v3_postgres_without_writes() {
    let storage = populated_v3();
    let result = upgrade(Arc::clone(&storage));
    assert!(matches!(result, Err(CorpusSchemaUpgradeError::Corpus(CorpusKitError::StoreUnavailable(ref message))) if message.contains("PostgreSQL")));
    assert_v3_unchanged(storage.as_ref());
}
