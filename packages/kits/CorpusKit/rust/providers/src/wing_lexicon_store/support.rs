//! The store's shared constants and error mappings, and the timestamp check
//! every write runs.

use persistence_kit::StorageError;
use persistence_kit::timestamp::{MAX_ROUND_TRIP_MS, MIN_ROUND_TRIP_MS};

use super::WingLexiconError;

pub(super) const VERSION: &str = "wing-lexicon-current-v1";
pub(super) const TABLE: &str = "corpus_wing_lexicon_payload";
pub(super) fn storage_error(error: impl std::fmt::Display) -> WingLexiconError { WingLexiconError::Storage(error.to_string()) }
pub(super) fn transaction_error(error: impl std::fmt::Debug) -> StorageError { StorageError::BackendError { underlying: format!("{error:?}") } }

/// Public instants are whole seconds, while counts and references store epoch
/// milliseconds. Validate multiplication and the storage ISO8601 window before
/// storage work: its formatter clamps out-of-window dates instead of refusing them.
pub(super) fn timestamp_millis(now_secs: i64) -> Result<i64, WingLexiconError> {
    now_secs.checked_mul(1_000)
        .filter(|millis| (MIN_ROUND_TRIP_MS..=MAX_ROUND_TRIP_MS).contains(millis))
        .ok_or_else(|| storage_error("wing lexicon timestamp is outside the supported ISO8601 millisecond range"))
}
