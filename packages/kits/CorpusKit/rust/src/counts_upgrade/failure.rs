// failure.rs: `failure`, the store error of a retired-counts phase.

use crate::CorpusKitError;

pub(super) fn failure(phase: &str, key: &str, error: impl std::fmt::Display) -> CorpusKitError {
    CorpusKitError::StoreUnavailable(format!("retired counts {phase} [{key}]: {error}"))
}
