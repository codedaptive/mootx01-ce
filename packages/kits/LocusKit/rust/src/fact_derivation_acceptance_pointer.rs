//! The raw acceptance pointer a derivation-protocol owner returns.

/// The raw accepted result and source revision for a work-key digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactDerivationAcceptancePointer {
    /// The accepted result's identifier.
    pub result_id: String,
    /// The accepted result's source-revision digest.
    pub source_revision_digest: String,
}
