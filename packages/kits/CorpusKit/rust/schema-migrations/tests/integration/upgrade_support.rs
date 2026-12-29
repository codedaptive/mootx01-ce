use corpus_kit::EmbeddingModelConfig;
use corpus_kit_schema_migrations::{upgrade_corpus_schema, CorpusSchemaUpgradeError};
use persistence_kit::{inmemory::InMemoryStorage, ColumnDeclaration, SchemaDeclaration, Storage, TableDeclaration};
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;
use queuekit::{persistencekit::PersistenceKitBackend, QueueKit};
use std::sync::Arc;
use uuid::Uuid;

pub(crate) const UPGRADE_NOW: i64 = 1_800_000_000_000;

pub(crate) fn upgrade_queue() -> QueueKit<PersistenceKitBackend> {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    PersistenceKitBackend::open_schema(storage.as_ref()).unwrap();
    QueueKit::new(PersistenceKitBackend::new(storage))
}

pub(crate) fn upgrade_at(storage: Arc<dyn Storage>, now_millis: i64) -> Result<(), CorpusSchemaUpgradeError> {
    upgrade_corpus_schema(
        storage,
        Some(&mint_schema_upgrade_admission()),
        &upgrade_queue(),
        &[EmbeddingModelConfig::Deterministic],
        now_millis,
    )
}

pub(crate) fn upgrade(storage: Arc<dyn Storage>) -> Result<(), CorpusSchemaUpgradeError> {
    upgrade_at(storage, UPGRADE_NOW)
}

pub(crate) fn declare_manifest(storage: &dyn Storage) {
    storage.migrate(&SchemaDeclaration::new("UpgradeCountsManifest", 1, vec![TableDeclaration::new(
        "manifest",
        vec![ColumnDeclaration::text("key"), ColumnDeclaration::text("value")],
        vec!["key".into()],
    )])).unwrap();
}
