//! Requires an active cipher on a keyed schema.

#[cfg(test)]
use crate::CIPHER_STATUS_OVERRIDE;
use crate::{MigrationResult, check_cipher_status, sql_identifier_quoted, sqlite_error, sqlite_message};
use rusqlite::{Connection, OptionalExtension};

/// Reads `PRAGMA <quoted schema>.cipher_status` and requires exactly the text
/// `1`. Successful keying can leave no codec after SQLCipher's failed first
/// initialization; this permanent check (ruling R-245) refuses that connection before
/// any write. It changes no connection state. Query failures carry SQLite's
/// message and result codes, never the statement. A test override skips the query.
pub fn require_cipher_active(conn: &Connection, schema: &str) -> MigrationResult<()> {
    #[cfg(test)]
    {
        let overridden = CIPHER_STATUS_OVERRIDE.with(|cell| cell.borrow().clone());
        if let Some(status) = overridden {
            return check_cipher_status(status.as_deref(), schema);
        }
    }
    let sql = format!("PRAGMA {}.cipher_status;", sql_identifier_quoted(schema));
    let status = conn
        .query_row(&sql, [], |row| row.get::<_, Option<String>>(0))
        .optional()
        .map(Option::flatten)
        .map_err(|e| {
            let detail = match &e {
                rusqlite::Error::SqliteFailure(code, _)
                | rusqlite::Error::SqlInputError { error: code, .. } => format!(
                    "{}; rc={} extended={}",
                    sqlite_message(&e), i32::from(code.extended_code) & 0xff, i32::from(code.extended_code)
                ),
                _ => format!("{}; rc=unavailable extended=unavailable", sqlite_message(&e)),
            };
            sqlite_error("cipher status", detail)
        })?;
    check_cipher_status(status.as_deref(), schema)
}
