//! The ROWID PASS of the export.

use crate::{MigrationResult, exec, free_rowid_alias, keyless_plain_tables, rewrite_with_rowids, rowid_step_error, visible_columns};
use rusqlite::Connection;

/// The ROWID PASS. Runs in `export_encrypted_copy`'s step-8 closure, after
/// `sqlcipher_export` has copied the rows and before the copy is detached, and
/// writes each eligible table of the copy back with its source rowids. Each rewritten
/// table is then compared with the source, so a copy that does not match its source
/// fails the export rather than being written out.
///
/// `sqlcipher_export` copies a table with `INSERT INTO target.t SELECT * FROM
/// main.t`. When the target table has no INTEGER PRIMARY KEY and no index, SQLite
/// assigns new rowids in scan order, so the survivors of a `DELETE` in the source
/// come back as 1, 2, 3 instead of keeping their rowids. A rowid is what anything
/// that stores it refers to, so the copy must keep the source's. The rewrite in
/// `rewrite_with_rowids` names the rowid in its INSERT, so the engine has no rowid
/// to assign.
///
/// `sqlcipher_export` also writes the source's triggers, views and virtual tables
/// into the copy's schema, after the rows. This pass runs on the connection that
/// ran the export, before DETACH, and that connection does not reload the copy's
/// schema, so the DELETE and INSERT fire none of the copied triggers. A pass run
/// after a DETACH and a re-ATTACH would fire them and write log rows into the copy
/// (`export_rowid_v06_trigger_log_is_copied_exactly` is the tripwire).
///
/// A table no rowid alias can reach is left exactly as `sqlcipher_export` copied
/// it (`free_rowid_alias`). Every statement here runs on the step-8 connection, so
/// a failure is an export failure and step 9 removes the copy.
///
/// The rewrite's INSERT re-applies the column affinity and the constraint clauses
/// of the copy's schema, which `sqlcipher_export` does not: it copies the stored
/// records as they are. So for the duration of the pass the connection runs with
/// `PRAGMA ignore_check_constraints = ON`, the same flag `sqlcipher_export` copies
/// under, and the value read before the pass is restored on the way out. The
/// restore is not observable from a test, because the export closes its own
/// connection when `export_encrypted_copy` returns. The pass's result is returned
/// first, so when the pass failed, that error is the one reported, and a restore
/// that also fails is not. When the pass succeeded, a failed restore is reported
/// as a `rowid` failure.
///
/// Cost: each eligible table is written twice, once by `sqlcipher_export` and once
/// by this pass, and then read back once more by the verification in
/// `rewrite_with_rowids`. The second write is the price of keeping the rowids
/// through the engine's copy, and the verification is the price of refusing a copy
/// that does not match its source.
pub(crate) fn restore_source_rowids(conn: &Connection) -> MigrationResult<()> {
    // Read before the pass changes it. A failed read changes nothing, so it returns
    // at once and no restore is owed.
    let previous: i64 = conn
        .query_row("PRAGMA ignore_check_constraints;", [], |row| row.get(0))
        .map_err(rowid_step_error)?;
    let pass = (|| -> MigrationResult<()> {
        exec(conn, "PRAGMA ignore_check_constraints = ON;", "rowid")?;
        for table in keyless_plain_tables(conn)? {
            let Some(alias) = free_rowid_alias(conn, &table)? else {
                continue;
            };
            let columns = visible_columns(conn, &table)?;
            rewrite_with_rowids(conn, &table, alias, &columns)?;
        }
        Ok(())
    })();
    // The restore runs on every path after the read. The value read is always 0 or
    // 1, so the statement is one of two fixed texts and no input reaches the SQL.
    let restore = if previous != 0 {
        "PRAGMA ignore_check_constraints = ON;"
    } else {
        "PRAGMA ignore_check_constraints = OFF;"
    };
    let restored = exec(conn, restore, "rowid");
    // `and` keeps the pass's error when the pass failed, and otherwise reports the
    // restore's result.
    pass.and(restored)
}
