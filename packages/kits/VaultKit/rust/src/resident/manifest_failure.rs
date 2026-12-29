//! `ManifestFailure`: which resident export-manifest step failed.

/// A resident export-manifest read or merge that failed; each logs one stderr
/// line (`manifest_failure_line`) and the cycle goes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ManifestFailure {
    /// The pre-clear's read: the pre-clear takes every path's text hash.
    PreClearRead,
    /// The startup restart read: every path is stampless.
    RestartRead,
    /// The pre-clear's merge: the manifest keeps what it held.
    PreClearMerge,
    /// A cycle's stamp commit: the manifest keeps what it held.
    StampMerge,
}
