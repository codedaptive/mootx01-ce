//! Reads the linked engine's cipher version.

use crate::{MigrationResult, sqlite_error, sqlite_message, sqlite_open_v2};
use rusqlite::OptionalExtension;

/// Reads `PRAGMA cipher_version` from the linked engine. An in-memory connection is
/// opened through `sqlite_open_v2`, so no file is opened, created or read, and an
/// initialization refusal propagates unchanged. On a build without a cipher the
/// pragma returns no row, which is information, not an error: `.optional()` turns
/// it into `None`, and a NULL row is flattened into the same `None`. Other failures
/// to open or run the connection are reported under the `cipher check` step.
pub(crate) fn live_cipher_version() -> MigrationResult<Option<String>> {
    let conn = sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())?
        .map_err(|e| sqlite_error("cipher check", sqlite_message(&e)))?;
    conn.query_row("PRAGMA cipher_version", [], |row| row.get::<_, Option<String>>(0))
        .optional()
        .map(Option::flatten)
        .map_err(|e| sqlite_error("cipher check", sqlite_message(&e)))
}
