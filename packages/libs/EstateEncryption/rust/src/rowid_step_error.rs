//! The error for a failed read in the ROWID PASS.

use crate::{MigrationError, sqlite_error, sqlite_message};

/// The error for a failed read in the ROWID PASS: the step is `rowid`, and the
/// detail is SQLite's own message, never the SQL (ER-1).
pub(crate) fn rowid_step_error(e: rusqlite::Error) -> MigrationError {
    sqlite_error("rowid", sqlite_message(&e))
}
