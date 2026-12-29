/// Whether refreshing the current estate manifest wrote a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManifestRefreshOutcome {
    /// The manifest was written.
    Written,
    /// The manifest already matched, so nothing was written.
    AlreadyMatched,
    /// Encryption is pending with no declaration to keep, so nothing was written.
    Pending,
}
