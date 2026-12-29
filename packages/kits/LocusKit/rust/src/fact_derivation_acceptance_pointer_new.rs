//! The unchecked constructor for `FactDerivationAcceptancePointer`.

use crate::fact_derivation_acceptance_pointer::FactDerivationAcceptancePointer;

impl FactDerivationAcceptancePointer {
    /// Creates a pointer without checking the result or its source revision.
    pub fn new(result_id: impl Into<String>, source_revision_digest: impl Into<String>) -> Self {
        Self { result_id: result_id.into(), source_revision_digest: source_revision_digest.into() }
    }
}
