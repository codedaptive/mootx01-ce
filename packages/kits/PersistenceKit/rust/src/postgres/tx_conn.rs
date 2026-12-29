//! `TxConn`: the transaction's bracket connection, locked per operation.

use super::*;

/// Shared handle to the single bracket connection, locked per operation,
/// with the transaction's B-2c state. Every sub-store holds a clone.
#[derive(Clone)]
pub(super) struct TxConn {
    pub(super) client: Arc<Mutex<PooledClient>>,
    pub(super) state: Arc<TxState>,
}

impl TxConn {
    /// Lock the bracket connection for one operation. Refused with
    /// `TransactionEnded` once a statement of the transaction has failed
    /// (PERSISTENCEKIT_SPEC B-2c): the server aborted the transaction, so a
    /// later statement could only fail, and a block that caught the first
    /// error must not get a COMMIT through.
    pub(super) fn lock(&self) -> StorageResult<MutexGuard<'_, PooledClient>> {
        self.state.ensure_open("operation")?;
        #[cfg(test)]
        if self.state.inject_statement_failure.swap(false, AtomicOrdering::SeqCst) {
            return Err(self.state.statement_failed(StorageError::BackendError {
                underlying: "injected statement failure".into(),
            }));
        }
        Ok(self.client.lock().unwrap())
    }

    /// Map a failed statement's driver error and mark the transaction ended.
    /// Used only on `execute` / `query` / `query_one` results, never on a
    /// decode, decrypt or validation error: those leave the server
    /// transaction intact.
    pub(super) fn statement_failed(&self, e: postgres::Error, table: &str) -> StorageError {
        self.state.statement_failed(map_pg_err(e, table))
    }
}
