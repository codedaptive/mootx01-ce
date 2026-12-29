use crate::error::LocusKitError;

/// Keeps `error` in `slot` for the caller to return after the source
/// transaction, and gives the closure the storage error that rolls it back.
/// The paths using it pass the caller's instant to `source_transaction`, whose
/// `StorageResult` closure cannot carry a typed refusal itself.
pub(crate) fn carry_out(slot: &mut Option<LocusKitError>, error: LocusKitError) -> persistence_kit::StorageError {
    *slot = Some(error);
    persistence_kit::StorageError::TransactionConflict { detail: "carried-out refusal".to_string() }
}
