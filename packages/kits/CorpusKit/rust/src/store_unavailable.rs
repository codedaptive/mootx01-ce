use crate::error::CorpusKitError;

/// Preserve the operation and lower-level error in a storage failure.
pub fn store_unavailable(op: &str, error: impl std::fmt::Debug) -> CorpusKitError {
    CorpusKitError::StoreUnavailable(format!("{op}: {error:?}"))
}
