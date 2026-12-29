use persistence_kit::StorageError;

/// Failure to open an ObserverSink stats store.
#[derive(Debug, Clone, PartialEq)]
pub enum ObserverSinkError {
    /// The stored schema requires an explicit upgrade.
    MigrationRequired { stored: i32, required: i32 },
    /// Storage refused the operation.
    Storage(StorageError),
}
