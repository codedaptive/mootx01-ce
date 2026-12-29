// Default busy-timeout for SQLite estates: 5.0 seconds. Single-process
// server model means concurrent writers are unlikely, but the timeout
// prevents instant failure if a background tool call and the startup
// open race on the same file.
pub(crate) const SQLITE_BUSY_TIMEOUT_SECS: f64 = 5.0;
