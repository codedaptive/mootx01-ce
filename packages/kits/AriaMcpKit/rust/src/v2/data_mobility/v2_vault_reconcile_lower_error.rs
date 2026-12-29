//! `V2VaultReconcileLowerError`: why a lower vault reconcile produced no result.

/// Why a lower vault reconcile produced no result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2VaultReconcileLowerError {
    /// The vault has no export manifest, so there is nothing to diff against;
    /// the caller's next step is an export.
    ManifestMissing,
    /// Any other failure: the estate is not the admitted one, the manifest is
    /// unreadable or, on apply, newer than this build can merge, or hashing,
    /// the selection or the import failed. It carries the cause, which goes
    /// to stderr only.
    Unavailable(String),
}
