//! What `lock_all` did.

/// Outcome returned by `lock_all`.
#[derive(Debug)]
pub enum LockOutcome {
    /// The daemon cleared all grants.
    Locked,
    /// The daemon is not running or refused the request.
    DaemonError(String),
    /// An I/O error occurred.
    IoError(String),
}
