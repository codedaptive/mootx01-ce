//! Helpers the `sqlite_init_once_tests` pieces share: the expected refusal and one
//! open through the public entry point.

use crate::*;

/// The exact refusal, independent of the entry point being tested.
pub(super) fn refusal(rc: i32) -> MigrationError {
    MigrationError::SqliteInitializeFailed { rc }
}

/// Opens one connection through the public entry point. `label` names the open in the panic
/// message. Both an initialization refusal and an ordinary open failure panic here, because
/// every caller needs a live connection.
pub(super) fn open_connection<P: AsRef<Path>>(label: &str, path: P) -> Connection {
    sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .unwrap_or_else(|refused| panic!("{label}: initialization refused the open: {refused}"))
        .unwrap_or_else(|failed| panic!("{label}: the ordinary open failed: {failed}"))
}
