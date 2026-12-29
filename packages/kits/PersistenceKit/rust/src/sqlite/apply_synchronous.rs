use rusqlite::Connection;

use crate::error::{StorageError, StorageResult};
use crate::storage::SqliteSynchronous;

pub(crate) fn apply_synchronous(conn: &Connection, level: SqliteSynchronous) -> StorageResult<()> {
    let want = match level {
        SqliteSynchronous::Normal => 1,
        SqliteSynchronous::Full => 2,
    };
    set_and_read_back(conn, "synchronous", want)?;
    #[cfg(target_vendor = "apple")]
    if level == SqliteSynchronous::Full {
        set_and_read_back(conn, "fullfsync", 1)?;
    }
    Ok(())
}

fn set_and_read_back(conn: &Connection, pragma: &str, want: i64) -> StorageResult<()> {
    let pragma_error = |e: rusqlite::Error| StorageError::BackendError {
        underlying: format!("sqlite pragmas: {e}"),
    };
    conn.execute_batch(&format!("PRAGMA {pragma} = {want};")).map_err(pragma_error)?;
    let got = conn
        .query_row(&format!("PRAGMA {pragma}"), [], |r| r.get::<_, i64>(0))
        .map_err(pragma_error)?;
    require_read_back(pragma, got, want)
}

fn require_read_back(pragma: &str, got: i64, want: i64) -> StorageResult<()> {
    if got == want {
        return Ok(());
    }
    Err(StorageError::BackendError {
        underlying: format!("sqlite open: {pragma} is {got}, not {want}"),
    })
}

#[cfg(test)]
#[path = "apply_synchronous_tests.rs"]
mod tests;
