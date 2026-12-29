//! Run a closure inside one transaction level.

use super::*;

/// Run `body` as one transaction level on `inner`'s connection: `BEGIN
/// IMMEDIATE`..`COMMIT` when no bracket is open, a SAVEPOINT inside the
/// calling thread's open bracket otherwise; `body` failing rolls the level
/// back.
///
/// It moves `tx_depth` without a `tx_coord` acquire. That is safe here and
/// only here: every caller holds a `WriteTurn` (so no other thread's bracket
/// can be open unless this thread owns it, and none can open meanwhile) and
/// holds the `inner` lock for the whole level, which returns `tx_depth` to
/// where it was before the lock is released, so no other thread ever sees the
/// level.
pub(super) fn in_one_level<T>(
    inner: &mut Inner,
    body: impl FnOnce(&rusqlite::Connection) -> StorageResult<T>,
) -> StorageResult<T> {
    inner.nest_begin().map_err(|e| map_sql_err(e, "<migration>"))?;
    match body(&inner.conn) {
        Ok(value) => {
            inner.nest_commit()?;
            Ok(value)
        }
        Err(e) => {
            inner.nest_rollback();
            Err(e)
        }
    }
}
