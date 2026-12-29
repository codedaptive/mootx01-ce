//! The shadow mutation busy predicate on `SynapseKitError`.

use super::SynapseKitError;
use crate::vector_store::SHADOW_BUSY;

impl SynapseKitError {
    /// True when this error is the shadow-boundary busy refusal: the
    /// `StoreUnavailable` the store returns to ordinary operations, claims
    /// and a second boundary while a shadow mutation transaction is open,
    /// and that the boundary returns while an ordinary operation is in
    /// flight. False for every other variant and every other
    /// `StoreUnavailable` payload. Lets callers recognise the refusal
    /// without matching its text.
    pub fn is_shadow_mutation_busy(&self) -> bool {
        matches!(self, Self::StoreUnavailable(detail) if detail == SHADOW_BUSY)
    }
}
