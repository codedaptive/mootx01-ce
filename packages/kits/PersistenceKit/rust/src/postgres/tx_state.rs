//! `TxState` (B-2c), its unwind guard and the COMMIT gate.

use super::*;

/// PERSISTENCEKIT_SPEC B-2c on PostgreSQL: whether a statement of this
/// transaction has failed.
///
/// After a statement error PostgreSQL aborts the transaction: every later
/// statement in it fails, and a COMMIT rolls it back while the client sees
/// success. So the first failed statement marks the transaction. That
/// statement fails with its own error; every later operation on the
/// transaction's stores, reads included, and the COMMIT fail with
/// `TransactionEnded`, even when the block caught the first error. No SAVEPOINT is
/// issued on PostgreSQL, so no statement error is scoped below the transaction.
#[derive(Default)]
pub(super) struct TxState {
    pub(super) changes: Mutex<PgChangeBuffer>,
    pub(super) ended: AtomicBool,
    /// The first failed statement's error text, for the refusals.
    detail: Mutex<String>,
    /// Test seam: the next `TxConn::lock` fails as a failed statement does.
    #[cfg(test)]
    pub(super) inject_statement_failure: AtomicBool,
}

impl TxState {
    /// Mark the transaction ended after a statement failed with `err`, and
    /// hand the error back unchanged. The first failure's text is kept.
    pub(super) fn statement_failed(&self, err: StorageError) -> StorageError {
        // The text is written before `ended` is set, under the same lock the
        // refusal reads it with, so a refusal never sees an empty detail. A
        // poisoned lock still holds the text; recover it rather than turn a
        // statement error into a panic.
        let mut detail = self.detail.lock().unwrap_or_else(|p| p.into_inner());
        if !self.ended.load(AtomicOrdering::SeqCst) {
            *detail = err.to_string();
            self.ended.store(true, AtomicOrdering::SeqCst);
        }
        err
    }

    /// Fail with `TransactionEnded` when a statement of this transaction has
    /// failed. `step` names what is refused: an operation, or the COMMIT.
    pub(super) fn ensure_open(&self, step: &str) -> StorageResult<()> {
        if !self.ended.load(AtomicOrdering::SeqCst) {
            return Ok(());
        }
        let detail = self.detail.lock().unwrap_or_else(|p| p.into_inner()).clone();
        Err(StorageError::TransactionEnded {
            detail: format!(
                "{step} refused: an earlier statement in the block failed and PostgreSQL aborted the transaction: {detail}"
            ),
        })
    }
}

/// Discards the bracket connection when the transaction unwinds from a panic
/// (see `PostgresStorage::transaction`). `transaction` clears `armed` once
/// its outcome is known, so the guard acts only on an unwind out of the
/// block or the COMMIT, never on a normal return.
pub(super) struct DiscardBracketOnUnwind {
    pub(super) conn: Arc<Mutex<PooledClient>>,
    pub(super) state: Arc<TxState>,
    pub(super) armed: bool,
}

impl Drop for DiscardBracketOnUnwind {
    fn drop(&mut self) {
        if self.armed {
            self.state.changes.lock().unwrap_or_else(|p| p.into_inner()).discard();
            // The block may have panicked while holding the lock.
            self.conn.lock().unwrap_or_else(|p| p.into_inner()).discard_in_place();
        }
    }
}

/// Run a transaction's block, then refuse its COMMIT when a statement in the
/// block failed (B-2c): the caller then takes the rollback path and the block
/// fails with `TransactionEnded`, even when it caught the statement's error.
/// A function of its own so a unit test drives it without a server.
pub(super) fn run_block_then_gate(
    ctx: &PgTransactionContext,
    block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
) -> StorageResult<()> {
    block(ctx)?;
    ctx.conn.state.ensure_open("COMMIT")
}
