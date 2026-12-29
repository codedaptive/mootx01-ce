//! Opens a raw connection, keyed when a key is given.

use crate::{MigrationResult, key_hex, raw_key_literal, require_cipher_active, sqlite_error, sqlite_message, sqlite_open_v2};
use std::path::Path;
use rusqlite::Connection;

/// Open a raw connection, keying it first when `key` is given, then immediately
/// requiring an active cipher on `main`, before any other statement or write.
/// A successful keying that leaves no codec (SQLCipher's failed first initialization)
/// is refused and the connection drops. The key becomes its SQL literal
/// through `raw_key_literal` before `sqlite_open_v2` runs, so a refused key
/// (any length but `INSTALL_KEY_BYTE_COUNT` bytes) leaves no file behind and no
/// SQL runs. An initialization refusal from `sqlite_open_v2` propagates unchanged.
/// A failed keying reports SQLite's message and primary/extended codes,
/// never SQL or key hex; non-SQLite errors use a fixed unavailable-code detail.
pub fn open_raw(path: &Path, key: Option<&[u8]>) -> MigrationResult<Connection> {
    let key_literal = key.map(|k| raw_key_literal(&key_hex(k))).transpose()?;
    let conn = sqlite_open_v2(path, rusqlite::OpenFlags::default())?
        .map_err(|e| sqlite_error("open", e.to_string()))?;
    if let Some(literal) = key_literal {
        conn.execute_batch(&format!("PRAGMA key = {literal};"))
            .map_err(|e| {
                let detail = match &e {
                    rusqlite::Error::SqliteFailure(code, _)
                    | rusqlite::Error::SqlInputError { error: code, .. } => format!(
                        "{}; rc={} extended={}",
                        sqlite_message(&e), i32::from(code.extended_code) & 0xff, i32::from(code.extended_code)
                    ),
                    _ => "keying failed; rc=unavailable extended=unavailable".to_string(),
                };
                sqlite_error("keying", detail)
            })?;
        require_cipher_active(&conn, "main")?;
    }
    Ok(conn)
}
