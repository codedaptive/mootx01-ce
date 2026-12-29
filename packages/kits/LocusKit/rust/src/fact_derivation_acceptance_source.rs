//! Acceptance answers supplied by the owner of the derivation protocol.

use crate::error::LocusKitError;
pub use crate::fact_derivation_acceptance_pointer::FactDerivationAcceptancePointer;

/// Answers the GLK-owned format and acceptance questions without extra checks.
///
/// The format answer is true iff the `GLKEstateFormat` ledger is above zero
/// and the registered format is 1.11 or later; a registered format with a
/// missing or malformed row is an error. The pointer answer is the raw `derivation_acceptance` row's
/// `(result_id, source_revision_digest)` for the work-key digest, or `None` when
/// no row exists, with no other check. These answers preserve direct-read results.
/// Each read operation snapshots its installed source once and uses that same
/// source for both questions; source errors propagate unchanged.
pub trait FactDerivationAcceptanceSource: Send + Sync {
    /// Answers only the estate-format branch of the binding-protocol probe.
    ///
    /// Returns false for a zero `GLKEstateFormat` ledger; otherwise returns true
    /// iff the registered format is 1.11 or later, and errors for a missing or
    /// malformed format row.
    fn carries_binding_protocol_by_estate_format(&self) -> Result<bool, LocusKitError>;

    /// Returns the raw acceptance pointer for this work-key digest, or `None`
    /// when there is no row, without validating the result or source revision.
    fn acceptance_pointer(&self, work_key_digest: &str) -> Result<Option<FactDerivationAcceptancePointer>, LocusKitError>;
}
