//! `Inner`'s transaction nesting: begin and commit of a level.

use super::*;

impl Inner {
    /// Open a transaction or a nested savepoint, depending on current depth.
    pub(super) fn nest_begin(&mut self) -> rusqlite::Result<()> {
        if self.tx_depth == 0 {
            self.conn.execute_batch(match self.phase {
                OpenPhase::Frozen(_) => "BEGIN DEFERRED",
                _ => "BEGIN IMMEDIATE",
            })?;
        } else {
            let sp = format!("SAVEPOINT tx_{}", self.tx_depth);
            self.conn.execute_batch(&sp)?;
        }
        self.change_marks.push(self.pending_changes.len());
        self.table_declaration_undo_marks.push(self.table_declaration_undos.len());
        self.tx_depth += 1;
        Ok(())
    }

    /// Commit the innermost transaction bracket.
    ///
    /// Depth ≥ 2 → `RELEASE SAVEPOINT tx_{depth-1}` (merges the innermost
    /// savepoint into its parent bracket without closing the outer transaction).
    ///
    /// If the COMMIT or RELEASE fails, this level is rolled back
    /// (`nest_rollback`) before the error is returned, so `tx_depth` always
    /// matches the connection: depth 0 after a failed COMMIT means the
    /// connection is outside any transaction. The callers release bracket
    /// ownership from that depth, and the foreign-write gate treats a
    /// released owner as "no bracket open"; leaving the SQL transaction open
    /// behind a released owner would let another thread's write run inside it.
    ///
    /// A transaction that ended underneath its block (PERSISTENCEKIT_SPEC
    /// B-2c) is not committed or released: the level rolls back and the call
    /// fails with `TransactionEnded`.
    pub(super) fn nest_commit(&mut self) -> StorageResult<()> {
        if self.tx_depth == 0 {
            // Mismatched commit — defensive no-op; the caller has a bug.
            return Ok(());
        }
        if let Err(ended) = self.ensure_open(if self.tx_depth == 1 { "COMMIT" } else { "RELEASE" }) {
            self.nest_rollback();
            return Err(ended);
        }
        if self.tx_depth == 1 && self.poisoned {
            self.nest_rollback();
            return Err(map_sql_err(
                rusqlite::Error::SqliteFailure(
                    rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ABORT),
                    Some("a nested level could not be rolled back; the transaction rolls back as a whole".into()),
                ),
                "<transaction>",
            ));
        }
        let statement = if self.tx_depth == 1 {
            "COMMIT".to_string()
        } else {
            format!("RELEASE SAVEPOINT tx_{}", self.tx_depth - 1)
        };
        if let Err(e) = self.conn.execute_batch(&statement) {
            self.nest_rollback();
            return Err(map_sql_err(e, "<transaction>"));
        }
        self.tx_depth -= 1;
        self.change_marks.pop();
        self.table_declaration_undo_marks.pop();
        if self.tx_depth == 0 {
            self.table_declaration_undos.clear();
            self.commits += 1;
            // The outer COMMIT succeeded: deliver the transaction's changes,
            // once, in write order. A released SAVEPOINT keeps its entries
            // for the enclosing level to deliver or discard.
            for change in std::mem::take(&mut self.pending_changes) {
                self.observers.emit_notification(change);
            }
        }
        Ok(())
    }
}
