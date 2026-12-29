use super::ManagerError;

impl From<persistence_kit::StorageError> for ManagerError {
    fn from(e: persistence_kit::StorageError) -> Self {
        ManagerError::Storage {
            reason: format!("{e:?}"),
        }
    }
}
