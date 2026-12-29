use persistence_kit::StorageError;

#[derive(Debug, Clone, PartialEq)]
pub enum MatrixRecordError {
    Storage(StorageError),
    Corrupt(String),
    WorkingSetLimit(String),
    PublicationConflict,
    SourceChanged,
    MaintenanceUnavailable,
    Cancelled,
    ThreadUnavailable(String),
}

impl std::error::Error for MatrixRecordError {}

impl From<StorageError> for MatrixRecordError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}
