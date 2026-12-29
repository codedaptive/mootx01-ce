//! `JsonImportFailure`: why a seed JSON import failed.

/// Import failures preserve the v1 distinction between an input refusal and
/// an operational import failure while giving v2 a typed, non-rendered seam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonImportFailure {
    Adapter(String),
    /// The seed file failed to decode or validate (`VaultKitError::SeedFileInvalid`);
    /// the message names the first offending element and is the caller's to fix.
    InvalidSeed(String),
    Failed(String),
}
