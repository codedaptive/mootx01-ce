use super::{chunk_write, corpus_error, Erasure, GuardedTable, SyncWrite, TransactionHandles};
use crate::erasure_store::ERASURES_TABLE;
use crate::estate_clock::EstateClocks;
use crate::sync_engine_state_store::{initialized_engines_in, CorpusSyncEngineKind};
use persistence_kit::{
    AuditLog, BlobStore, IsolationLevel, RowHandle, RowStore, Storage, StorageError,
    StorageResult, StorageTransaction, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The row store behind the seam.
pub(super) struct InboundRows {
    pub(super) base: Arc<dyn RowStore>,
    /// The storage a direct (non-transaction) chunk or erasure write opens its transaction
    /// on, so the read that decides the rule and the write commit together. `None` inside a
    /// block.
    pub(super) owner: Option<Arc<dyn Storage>>,
    /// The wrapped storage. A stored erasure stamp raises its shared estate chunk clock
    /// (`EstateClocks::shared`), the clock a `Corpus` over the same storage stamps with.
    pub(super) clocks_of: Arc<dyn Storage>,
    pub(super) enabling: Option<CorpusSyncEngineKind>,
    pub(super) blobs: Arc<dyn BlobStore>,
    pub(super) audit: Arc<dyn AuditLog>,
}

impl InboundRows {
    /// Apply one sync-tagged write under the rules of the module doc. A guarded table is
    /// matched by `GuardedTable::named` whatever the ASCII case of `table`; its rule writes under
    /// the lower-case constant (`CHUNKS_TABLE`, `ERASURES_TABLE`) and the returned handle names
    /// it. `table` itself reaches the backend only for a table that is not guarded.
    pub(super) fn write_sync(&self, table: &str, values: BTreeMap<String, TypedValue>, write: SyncWrite<'_>) -> StorageResult<RowHandle> {
        match GuardedTable::named(table) {
            Some(GuardedTable::Chunks) => {
                // The block runs once per transaction attempt; each attempt applies the rule
                // to its own copy of the values.
                self.in_transaction(&mut |txn| {
                    chunk_write(txn.row_store().as_ref(), values.clone(), write, &||
                        initialized_engines_in(txn.row_store().as_ref(), &self.clocks_of, self.enabling).map(|_| ()))
                })
            }
            Some(GuardedTable::Erasures) => {
                // Whichever write the row arrived on, it is merged by `merge_into`, which writes
                // on `id`: the caller's conflict columns are not used (SPEC § 13.4).
                let erasure = Erasure::read(&values)?;
                let mut stored = None;
                let handle = self.in_transaction(&mut |txn| {
                    let engines = initialized_engines_in(txn.row_store().as_ref(), &self.clocks_of, self.enabling)?;
                    stored = Some(erasure.apply(txn, &engines)?);
                    Ok(RowHandle::new(ERASURES_TABLE, erasure.id))
                })?;
                // C1: no later chunk stamp on this estate is at or below the stored erasure.
                // Raised after the write (after the commit, for a direct call). A raise that
                // outlives a rolled-back block only leaves the clock higher, which is safe.
                if let Some(stored) = stored {
                    EstateClocks::shared(&self.clocks_of)
                        .and_then(|clocks| clocks.raise_chunks(stored))
                        .map_err(corpus_error)?;
                }
                Ok(handle)
            }
            None => match write {
                SyncWrite::Insert => self.base.insert_sync(table, values),
                SyncWrite::Upsert(conflict) => self.base.upsert_sync(table, values, conflict),
            },
        }
    }

    /// Run `body` on one transaction's row store: a new transaction on `owner` for a direct
    /// call, the block's own rows inside a block.
    fn in_transaction(&self, body: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<RowHandle>) -> StorageResult<RowHandle> {
        let Some(owner) = &self.owner else {
            return body(&TransactionHandles { rows: Arc::clone(&self.base), blobs: Arc::clone(&self.blobs), audit: Arc::clone(&self.audit) });
        };
        let mut handle = None;
        owner.transaction(IsolationLevel::Serializable, &mut |transaction| {
            handle = Some(body(transaction)?);
            Ok(())
        })?;
        handle.ok_or_else(|| StorageError::BackendError { underlying: "inbound write transaction returned no row".to_string() })
    }
}
