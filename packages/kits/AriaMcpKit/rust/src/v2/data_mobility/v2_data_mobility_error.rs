//! `V2DataMobilityError`: why a data-mobility operation did not complete.

use super::{V2DataMobilityOperation, V2ScoredRefusal, V2StorageRefusal};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2DataMobilityError {
    /// The operation could not run. It carries the cause, which the reply
    /// site writes to stderr; the `mobility_unavailable` envelope keeps its
    /// fixed message, so the cause never reaches the wire.
    Unavailable(String),
    OutcomeUnverified(V2DataMobilityOperation),
    /// The caller's input failed to decode — the only source is a JSON seed file
    /// (`V2JsonImportLowerError::InvalidSeed`). Rendered as the
    /// `invalid_argument` refusal carrying the message, never as
    /// `mobility_unavailable`, so the caller can tell "I wrote the file wrong"
    /// from "the estate is unavailable".
    InvalidArgument(String),
    /// The estate's storage was busy or unavailable
    /// (`V2JsonImportLowerError::Storage`, `V2ImportLowerError::Storage`). Rendered with the refusal's code,
    /// message and retryability instead of `mobility_unavailable`; `cause` is
    /// the underlying error, written to stderr and never put on the wire.
    Storage { refusal: V2StorageRefusal, cause: String },
    /// The vault has no export manifest to reconcile against
    /// (`V2VaultReconcileLowerError::ManifestMissing`). Rendered as the
    /// `vault_manifest_missing` refusal, which tells the caller to export first.
    VaultManifestMissing,
    /// A learned-scorer call refused before anything was applied. Rendered
    /// with the refusal's own code and message, Swift's twin.
    Scored(V2ScoredRefusal),
}
