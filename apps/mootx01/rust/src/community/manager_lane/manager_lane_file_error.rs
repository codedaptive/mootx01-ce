//! `ManagerLaneFileError`: why a manager lane file read or write failed.

use std::io;

/// The call that failed and its operating-system error code (0 when the
/// error carries none). On Windows, a failed owner-only create of a write's
/// temp file is `call: "owner-only access list"`, with the OS code when the
/// error carries one, else 0 (PersistenceKit's own failures, such as the token
/// or volume reads or a volume that keeps no access lists, carry none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManagerLaneFileError {
    pub call: &'static str,
    pub code: i32,
}

impl ManagerLaneFileError {
    /// The error `call` met, with its OS code.
    pub(super) fn io(call: &'static str, error: &io::Error) -> Self {
        Self { call, code: error.raw_os_error().unwrap_or(0) }
    }
}

#[cfg(test)] #[path = "manager_lane_file_error_tests.rs"] mod tests;
