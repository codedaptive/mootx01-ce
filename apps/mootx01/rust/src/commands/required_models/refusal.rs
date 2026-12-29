//! commands/required_models/refusal.rs — why a package was not staged or placed (shared by the `RequiredModels`
//! methods), and its conversion from a reason.

/// Why a package was not staged or placed.
pub(super) enum Refusal {
    /// A staging or placement failure, and whether the moved-aside earlier
    /// copy must be kept because it could not be put back (the reason names it).
    Failed { reason: String, keep_replaced: bool },
    ReleaseMissing { tag: String, asset: String, repository: String },
    ReleaseUnauthorized { tag: String, asset: String, repository: String },
    ReleaseCredentialsRefused { tag: String, asset: String, repository: String },
}

impl From<String> for Refusal {
    fn from(reason: String) -> Self { Refusal::Failed { reason, keep_replaced: false } }
}
