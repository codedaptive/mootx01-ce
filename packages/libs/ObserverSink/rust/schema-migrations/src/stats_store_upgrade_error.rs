use persistence_kit::StorageError;
use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

/// Failure to upgrade the ObserverSink stats store.
#[derive(Debug)]
pub enum StatsStoreUpgradeError {
    /// The upgrader did not admit this request.
    NotAdmitted(SchemaUpgradeNotAdmitted),
    /// Storage could not complete the upgrade.
    Storage(StorageError),
}
