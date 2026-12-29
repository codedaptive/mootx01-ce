//! `manifest_failure_line`: the stderr line a resident export-manifest failure
//! logs.

use std::fmt::Display;

use super::manifest_failure::ManifestFailure;

/// The one stderr line logged when `failure` happened with `error`. After
/// the prefix it reads as the Swift resident service's log message.
pub(super) fn manifest_failure_line(failure: ManifestFailure, error: &dyn Display) -> String {
    let what = match failure {
        ManifestFailure::PreClearRead => "unreadable; pre-clear keeps the text hashes",
        ManifestFailure::RestartRead => "unreadable; restart treats every path as stampless",
        ManifestFailure::PreClearMerge => "pre-clear failed",
        ManifestFailure::StampMerge => "stamp failed",
    };
    format!("[vault-resident] export manifest {what}: {error}")
}
