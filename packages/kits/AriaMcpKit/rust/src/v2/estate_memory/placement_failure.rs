//! The refusal the v2 memory service returns when a memory's placement lookup fails.

use genius_locus_kit::VerbDispatchError;

use crate::v2::core_memory::V2MemoryFailure;

use super::failure::failure;

/// A failed placement lookup's refusal: one fixed message; the cause goes
/// to stderr only (ARIA_MCP_SPEC.md § 6.1), never to the caller.
pub(super) fn placement_failure(error: VerbDispatchError) -> V2MemoryFailure {
    eprintln!("memory placement lookup failed: {error:?}");
    failure("estate_unavailable", "The memory's placement is unavailable in the selected estate.")
}
