//! commands/models/refusal.rs — why a placement was refused (shared by the installer's methods),
//! and its conversions.

use super::FetchError;

/// Why a placement was refused, and whether the moved-aside earlier package
/// must be kept because it could not be put back: the reason names it.
pub(super) struct Refusal { pub(super) reason: String, pub(super) keep_replaced: bool }

impl From<String> for Refusal {
    fn from(reason: String) -> Self { Self { reason, keep_replaced: false } }
}

/// A failed fetch refuses the package with its reason; the manifest path
/// names no release, so the status is not read here.
impl From<FetchError> for Refusal {
    fn from(error: FetchError) -> Self { error.reason.into() }
}
