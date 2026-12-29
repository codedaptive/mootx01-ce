//! One step of an index-drop window as a gated write, and the failure text
//! every step reports.

use super::super::Inner;
use crate::{StorageError, StorageResult};

/// Run one window step through `run_write`, so its refusals (not activated, an
/// ended transaction) come first. `statement`, when given, makes the step's
/// SQL and runs it. The statement's own failure comes back as its text, never
/// as `run_write`'s `TransactionEnded`, whether or not SQLite ended the open
/// transaction; when it did, the transaction is marked ended, so later writes
/// and the commit refuse (PERSISTENCEKIT_SPEC B-2c).
pub(super) fn run_step(
    inner: &mut Inner,
    statement: Option<impl FnOnce() -> StorageResult<String>>,
) -> Result<(), String> {
    let outcome = inner
        .run_write(|inner| {
            let Some(statement) = statement else { return Ok(Ok(())) };
            Ok(statement().map_err(failure_text).and_then(|sql| execute(inner, &sql).map_err(sqlite_message)))
        })
        .map_err(failure_text)?;
    if inner.tx_depth > 0 && inner.conn.is_autocommit() {
        inner.ended = true;
    }
    outcome
}

/// Run `sql`. Under `cfg(test)` or `test-support`, an armed
/// `fail_next_window_statement` stands in for this statement ending the
/// transaction, with the same SQL as Swift's seam: inside a transaction, SQLite
/// rolls back, then the statement fails with SQLite's own message (with none
/// open, ROLLBACK itself fails).
fn execute(inner: &mut Inner, sql: &str) -> rusqlite::Result<()> {
    #[cfg(any(test, feature = "test-support"))]
    if std::mem::take(&mut inner.fail_next_window_statement) {
        return inner.conn.execute_batch("ROLLBACK; DROP TABLE \"injected_window_statement_failure\"");
    }
    inner.conn.execute_batch(sql)
}

/// SQLite's own message for a failed statement (rusqlite takes it from
/// `sqlite3_errmsg`, as Swift does), never the SQL or the error offset. With
/// no message, `code_to_str`'s wording, not SQLite's.
fn sqlite_message(error: rusqlite::Error) -> String {
    match error {
        rusqlite::Error::SqliteFailure(_, Some(message)) => message,
        rusqlite::Error::SqliteFailure(code, None) => rusqlite::ffi::code_to_str(i32::from(code.extended_code)).to_string(),
        rusqlite::Error::SqlInputError { msg, .. } => msg,
        other => other.to_string(),
    }
}

/// The failure's text. Matching Swift: a `BackendError`'s own text and a
/// `TransactionEnded`'s own detail. Not matching: any other error renders by
/// its Rust `Display`, where Swift uses `String(describing:)`.
pub(super) fn failure_text(error: StorageError) -> String {
    match error {
        StorageError::BackendError { underlying } => underlying,
        StorageError::TransactionEnded { detail } => detail,
        other => other.to_string(),
    }
}
