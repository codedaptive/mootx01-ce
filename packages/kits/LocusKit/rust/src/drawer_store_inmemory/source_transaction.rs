//! `DrawerStoreCore` source-write transactions with the caller's clock (`source_transaction`, `source_transaction_at`).
use super::*;

impl DrawerStoreCore {
    /// Write transaction at the caller's `isolation` and instant `now`
    /// (LOCUSKIT_SPEC I-6). With an observer installed it opens one session,
    /// runs the block over rows that report drawer changes to it, then finishes
    /// the session on the transaction's own rows at `now` before commit; a
    /// failing block skips `finish` and drops the session.
    pub(super) fn source_transaction(&self, isolation: IsolationLevel, now: i64,
        block: &mut dyn FnMut(&dyn persistence_kit::storage::StorageTransaction) -> persistence_kit::error::StorageResult<()>) -> persistence_kit::error::StorageResult<()> {
        let Some(observer) = self.source_mutation_observer.lock().unwrap().clone() else {
            return self.storage.transaction(isolation, block);
        };
        self.storage.transaction(isolation, &mut |tx| {
            let session = observer.session();
            block(&crate::source_mutation::SourceMutationTransaction { base: tx, session: session.clone(), now })?;
            session.finish(&tx.row_store(), now)
        })
    }

    /// Serializable source transaction with the caller's clock, including observer
    /// finish before commit (LOCUSKIT_SPEC I-8). Typed refusals survive rollback.
    pub(super) fn source_transaction_at<T>(
        &self,
        now: i64,
        mut block: impl FnMut(&dyn persistence_kit::storage::StorageTransaction) -> Result<T, LocusKitError>,
    ) -> Result<T, LocusKitError> {
        let observer = self.source_mutation_observer.lock()
            .map_err(|e| LocusKitError::DatabaseUnavailable(e.to_string()))?.clone();
        let mut output = None;
        let transaction = self.storage.transaction(IsolationLevel::Serializable, &mut |tx| {
            output = None;
            let session = observer.as_ref().map(|observer| observer.session());
            let observed = session.as_ref().map(|session| crate::source_mutation::SourceMutationTransaction {
                base: tx, session: session.clone(), now,
            });
            let result = match observed.as_ref() {
                Some(observed) => block(observed),
                None => block(tx),
            };
            match result {
                Ok(value) => {
                    output = Some(Ok(value));
                    if let Some(session) = session {
                        session.finish(&tx.row_store(), now)?;
                    }
                    Ok(())
                }
                Err(error) => {
                    output = Some(Err(error));
                    Err(persistence_kit::StorageError::ConstraintViolation {
                        detail: "source transaction refused".to_string(),
                    })
                }
            }
        });
        transaction.map_err(|error| match output.take() {
            Some(Err(refusal)) => refusal,
            _ => LocusKitError::Storage(error),
        })?;
        output.ok_or_else(|| LocusKitError::DatabaseUnavailable(
            "source transaction produced no result".to_string(),
        ))?
    }
}
