use persistence_kit::StorageError;

/// Map any CorpusKit error inside a storage call to an operational BackendError,
/// preserving its display text rather than treating it as malformed inbound data.
pub(super) fn corpus_error(error: crate::error::CorpusKitError) -> StorageError {
    StorageError::BackendError { underlying: error.to_string() }
}
