use super::*;

/// Why `apply_record` did not apply a record. `Refused` is a storage refusal
/// (`StorageError::ConstraintViolation`) from the write that applies the
/// record, in a tombstone arm or an insert/update arm: a deterministic answer
/// from the storage's own rules that a retry would only repeat. `Failed` is
/// anything else, transient storage errors and the side-table bookkeeping
/// writes included. The pull loop counts both as a conflict; the schema-skew
/// replay drops a refused record from its queue, tombstone or not, and keeps
/// everything else queued (ruling R-7).
#[derive(Debug)]
///
/// The variants carry no payload: no caller reads the error, and a refusal's
/// detail can carry a peer's values, so it is never logged.
pub(super) enum ApplyFailure {
    Refused,
    Failed,
}

impl ApplyFailure {
    /// Classify a storage error from the write that applies a record: a
    /// tombstone arm's delete, or an insert/update arm's upsert or insert,
    /// direct or inside its transaction.
    pub(super) fn from_storage(error: StorageError) -> Self {
        match error {
            StorageError::ConstraintViolation { .. } => ApplyFailure::Refused,
            _ => ApplyFailure::Failed,
        }
    }
}

impl From<SyncError> for ApplyFailure {
    fn from(_: SyncError) -> Self { ApplyFailure::Failed }
}
