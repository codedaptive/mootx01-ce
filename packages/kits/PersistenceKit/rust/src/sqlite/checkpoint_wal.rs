//! One WAL checkpoint on demand (`Storage::checkpoint_wal`).
//!
//! It runs `PRAGMA wal_checkpoint(<mode>)` on the storage's connection and
//! returns the row. It writes no rows, so it takes no write turn, and it
//! leaves every deferred-checkpoint and bulk-write bracket's depth and
//! threshold as they are.

use super::{map_sql_err, SqliteStorage};
use crate::{StorageError, StorageResult, WalCheckpointMode, WalCheckpointResult};

const OP: &str = "checkpoint_wal";

pub(super) fn checkpoint_wal(
    storage: &SqliteStorage,
    mode: WalCheckpointMode,
) -> StorageResult<WalCheckpointResult> {
    let mut inner = storage.inner.lock().map_err(|_| StorageError::BackendError {
        underlying: format!("{OP}: the connection lock is poisoned"),
    })?;
    inner.require_activated(OP)?;
    if inner.tx_depth > 0 || inner.read_snapshot_owner.is_some() {
        return Err(StorageError::BackendError {
            underlying: format!("{OP}: a transaction is open on this storage"),
        });
    }
    let (busy, log, checkpointed) = inner
        .conn
        .query_row(pragma(mode), [], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))
        })
        .map_err(|e| map_sql_err(e, "<wal_checkpoint>"))?;
    Ok(WalCheckpointResult { busy: busy != 0, log, checkpointed })
}

/// The `PRAGMA wal_checkpoint` statement for `mode`.
fn pragma(mode: WalCheckpointMode) -> &'static str {
    match mode {
        WalCheckpointMode::Passive => "PRAGMA wal_checkpoint(PASSIVE)",
        WalCheckpointMode::Truncate => "PRAGMA wal_checkpoint(TRUNCATE)",
    }
}
