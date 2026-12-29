//! `with_transaction`: one `Storage::transaction` with the caller's own error type.

use super::{IsolationLevel, Storage, StorageTransaction};
use crate::error::StorageError;

/// Run `block` in one `storage.transaction(isolation, ..)` with the caller's
/// own error type (PERSISTENCEKIT_SPEC B-2a).
///
/// `Storage::transaction` is object-safe, so its block returns
/// `StorageResult<()>`. A kit whose block fails with its own error uses this:
/// the block's `Err(e)` rolls the transaction back and is returned unchanged;
/// a failure of the transaction itself (BEGIN, COMMIT, `TransactionEnded`) is
/// converted with `storage_error`. The block writes through the handles it
/// is given, so on every backend its writes are in the transaction. A panic
/// in the block rolls back and releases the transaction like any other block.
pub fn with_transaction<E>(
    storage: &dyn Storage,
    isolation: IsolationLevel,
    mut block: impl FnMut(&dyn StorageTransaction) -> Result<(), E>,
    storage_error: impl FnOnce(StorageError) -> E,
) -> Result<(), E> {
    let mut failure: Option<E> = None;
    let result = storage.transaction(isolation, &mut |txn| match block(txn) {
        Ok(()) => Ok(()),
        Err(error) => {
            failure = Some(error);
            // Any Err rolls the transaction back; the caller's error is
            // returned below in its place.
            Err(StorageError::BackendError { underlying: "the block failed; the transaction rolled back".into() })
        }
    });
    match (failure, result) {
        (Some(error), _) => Err(error),
        (None, Err(error)) => Err(storage_error(error)),
        (None, Ok(())) => Ok(()),
    }
}
