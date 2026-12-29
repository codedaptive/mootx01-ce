use persistence_kit::*;

use super::MatrixRecordError;

pub(super) fn serializable_transaction(
    storage: &dyn Storage,
    block: &mut dyn FnMut(&dyn StorageTransaction) -> Result<(), MatrixRecordError>,
) -> Result<(), MatrixRecordError> {
    let mut refusal = None;
    let outcome = storage.transaction(IsolationLevel::Serializable, &mut |tx| {
        refusal = None;
        block(tx).map_err(|error| match error {
            MatrixRecordError::Storage(error) => error,
            refused => {
                let rollback = StorageError::BackendError {
                    underlying: refused.to_string(),
                };
                refusal = Some(refused);
                rollback
            }
        })
    });
    match refusal {
        Some(refused) => Err(refused),
        None => Ok(outcome?),
    }
}
