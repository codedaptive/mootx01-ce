//! The process's recorded first SQLite initialization.

/// The return code `sqlite_initialize_result` records on its first call, failure included.
/// Set at most once and never cleared; nothing else writes it.
pub(crate) static SQLITE_INITIALIZE_RESULT: std::sync::OnceLock<i32> = std::sync::OnceLock::new();

/// Runs `sqlite3_initialize()` on the first call only and records its return code, failure
/// included; every later call returns the recorded code. Every open routed through
/// `sqlite_open_v2` reads it and never a later `sqlite3_initialize()`, which can return
/// `SQLITE_OK` after SQLCipher's extra initialization failed and so hide the failure.
/// The record is the process's first initialization only when no other code initialized
/// SQLite before the first call. An earlier unrouted initialization, such as an unrouted
/// open's implicit one, is not recorded and cannot be recovered; if it failed, this call
/// can record `SQLITE_OK`.
pub(crate) fn sqlite_initialize_result() -> i32 {
    *SQLITE_INITIALIZE_RESULT.get_or_init(|| unsafe { rusqlite::ffi::sqlite3_initialize() })
}
