use std::sync::Arc;

use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{EstateConfiguration, Storage};
use persistence_kit_schema_migrations::{upgrade_storage_layout, SchemaUpgradeAdmission};
use queuekit::persistencekit::PersistenceKitBackend;
use queuekit::{QueueBackend, QueueKit};

use super::StepCause;

pub(super) fn estate_queue(
    estate: &EstateConfiguration,
    admission: &SchemaUpgradeAdmission,
) -> Result<QueueKit<Box<dyn QueueBackend>>, StepCause> {
    let configuration = estate.queue_sibling("queue.sqlite").map_err(|e| {
        StepCause::owner_display(e).context("PersistenceKit EstateConfiguration::queue_sibling: queue sibling path")
    })?;
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(configuration)
        .map_err(|e| StepCause::owner_display(e).context("PersistenceKit SqliteStorage::new: queue open"))?);
    upgrade_storage_layout(storage.as_ref(), Some(admission)).map_err(|e| {
        StepCause::owner_display(e).context("PersistenceKitSchemaMigrations upgrade_storage_layout: queue storage layout")
    })?;
    PersistenceKitBackend::open_schema(storage.as_ref()).map_err(|e| {
        StepCause::owner_display(e).context("QueueKit PersistenceKitBackend::open_schema: queue schema open")
    })?;
    Ok(QueueKit::new(Box::new(PersistenceKitBackend::new(storage)) as Box<dyn QueueBackend>))
}
