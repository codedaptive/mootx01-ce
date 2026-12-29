use persistence_kit::StorageError;

pub(crate) fn operational(message: &str) -> StorageError {
    StorageError::BackendUnavailable { reason: message.into() }
}
