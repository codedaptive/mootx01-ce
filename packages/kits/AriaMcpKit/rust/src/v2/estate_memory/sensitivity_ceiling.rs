use locus_kit::adjectives::AdjectiveSensitivity;

use crate::v2::core_memory::V2MemoryOperationContext;

use super::sensitivity::sensitivity;

/// Map the optional sensitivity ceiling from context to an AdjectiveSensitivity.
///
/// When no explicit ceiling grant is active, defaults to Elevated, the
/// default ceiling for ungated reads.
///
/// Normal is the wire-encoded floor for sensitivity values (raw 0); Elevated
/// (raw 16) is the default grant ceiling meaning "readable without a special
/// grant, but not publicly listed". Using Normal here would silently filter
/// Elevated-sensitivity tunnel endpoints from depth:full reads.
pub(super) fn sensitivity_ceiling(context: &V2MemoryOperationContext) -> AdjectiveSensitivity {
    context.sensitivity_ceiling.map(sensitivity).unwrap_or(AdjectiveSensitivity::Elevated)
}
