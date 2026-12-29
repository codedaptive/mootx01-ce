//! `MemoryListAuthorizedContext`: the admission the selected surface returns
//! for one memory list call.

use genius_locus_kit::EstateHandle;
use uuid::Uuid;

/// The selected surface owns policy and estate selection. Generation is
/// returned by that authority and is never synthesized from a local counter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryListAuthorizedContext {
    pub estate_id: Uuid,
    pub estate_handle: EstateHandle,
    pub caller_binding: String,
    pub context_id: String,
    pub policy_version: String,
    pub authorization_generation: String,
}
