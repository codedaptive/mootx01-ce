//! `V2MemoryMutationAdmission`: what the authority hands the service for one
//! admitted write.

use genius_locus_kit::EstateHandle;
use locus_kit::adjectives::AdjectiveSensitivity;
use uuid::Uuid;

/// Authority output for one admitted write.  It contains only the selected
/// estate, the caller binding (who the write runs as, and the name its audit
/// records carry), the authority-owned clock and the caller's sensitivity
/// ceiling; it intentionally carries no drawer visibility or request context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2MemoryMutationAdmission {
    pub estate_id: Uuid,
    pub estate_handle: EstateHandle,
    pub caller_binding: crate::v2::caller_binding::V2CallerBinding,
    pub now_millis: i64,
    pub authorization_generation: String,
    /// Sensitivity ceiling (the caller's unlock).  For every write operation
    /// except the tombstone, a memory whose sensitivity adjective exceeds it
    /// is treated as absent, producing an identical `memory_not_found` refusal
    /// regardless of whether the row exists.  The tombstone (`erase`) passes
    /// it down to the storage transaction instead, where a record above it is
    /// skipped and counted (LOCUSKIT_SPEC § B-8c).
    pub maximum_sensitivity: AdjectiveSensitivity,
}
