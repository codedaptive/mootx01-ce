//! The refusal text of a shadow-boundary busy refusal.

/// The refusal text a shadow-boundary busy `StoreUnavailable` carries.
pub(crate) const SHADOW_BUSY: &str = "vector store is inside a shadow mutation transaction";
