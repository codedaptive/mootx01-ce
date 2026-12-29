//! Runs one statement, mapping failure to `MigrationError`.

use crate::{MigrationResult, sqlite_error, sqlite_message};
use rusqlite::Connection;

/// Run one statement, mapping failure to `MigrationError`. `step` is the human
/// name reported on failure, escaped for display like every other step. The
/// failure detail is SQLite's own message (`sqlite_message`), never the SQL.
/// Every library caller passes fixed text except the ATTACH in `export_encrypted_copy`,
/// which embeds the key hex; a parse failure of that ATTACH stops in the path
/// literal, before the key (SPEC § 12). A successful ATTACH is immediately
/// followed by `require_cipher_active`, which refuses a missing codec
/// before the export writes; ATTACH failure details remain SQLite's own message.
pub fn exec(conn: &Connection, sql: &str, step: &str) -> MigrationResult<()> {
    conn.execute_batch(sql)
        .map_err(|e| sqlite_error(step, sqlite_message(&e)))
}
