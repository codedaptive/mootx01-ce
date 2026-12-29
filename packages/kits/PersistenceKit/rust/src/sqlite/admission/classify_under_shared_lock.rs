use rusqlite::Connection;

use super::{SqliteEstateFileState, SqliteJournalFormat};
use crate::{StorageError, StorageResult};

/// Classify the file from the admission's own connection, inside one read
/// transaction, so every answer comes from the same shared lock: the schema
/// read decodes page 1 (with the key, when keyed), `page_count` 0 is an empty
/// file, and `journal_mode` reports `wal` exactly when header bytes 18-19
/// select WAL (SQLite opens such a file in WAL mode on its first read).
///
/// The header bytes are read through the engine rather than from a second
/// file descriptor: closing any other descriptor on the main file releases
/// every POSIX lock this process holds on it, the shared lock this read takes
/// included, which is the hazard SQLite's own documentation warns against.
/// A successful unkeyed read means the plaintext magic was present (SQLite
/// refuses a file without it); a successful keyed read is a SQLCipher file.
pub(super) fn classify_under_shared_lock(conn: &Connection, keyed: bool) -> StorageResult<SqliteEstateFileState> {
    let classify_err = |e: rusqlite::Error| StorageError::BackendError {
        underlying: format!("admission: classify: {e}"),
    };
    conn.execute_batch("BEGIN").map_err(classify_err)?;
    let read = (|| -> rusqlite::Result<(i64, String)> {
        conn.query_row("SELECT count(*) FROM sqlite_schema", [], |r| r.get::<_, i64>(0))?;
        let pages = conn.query_row("PRAGMA page_count", [], |r| r.get::<_, i64>(0))?;
        let journal_mode = conn.query_row("PRAGMA journal_mode", [], |r| r.get::<_, String>(0))?;
        Ok((pages, journal_mode))
    })();
    let (pages, journal_mode) = match read {
        Ok(read) => read,
        Err(e) => {
            let _ = conn.execute_batch("ROLLBACK");
            return Err(classify_err(e));
        }
    };
    conn.execute_batch("COMMIT").map_err(classify_err)?;
    Ok(if pages == 0 {
        SqliteEstateFileState::Empty
    } else if keyed {
        SqliteEstateFileState::Ciphertext
    } else if journal_mode.eq_ignore_ascii_case("wal") {
        SqliteEstateFileState::Plaintext { journal: SqliteJournalFormat::Wal }
    } else {
        SqliteEstateFileState::Plaintext { journal: SqliteJournalFormat::Rollback }
    })
}
