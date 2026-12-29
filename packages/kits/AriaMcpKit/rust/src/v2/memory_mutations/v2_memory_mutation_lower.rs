//! `V2MemoryMutationLower`: the direct lower-kit seam of the memory mutation
//! service.

use uuid::Uuid;

use super::{
    V2EraseLowerOutcome, V2LinkMemoriesRequest, V2LowerFailure, V2MemoryMutationAdmission, V2TunnelDecision,
    V2TunnelReviewReceipt, V2UpdateMutation,
};

/// Direct lower-kit interface.  `CoordinatorMemoryMutationLower` is the only
/// production implementation; keeping this narrow trait makes the typed
/// service testable without a JSON/text adapter.
///
/// Every `stored_id` is the drawer's id text exactly as the store holds it,
/// as the authority's `resolve_memory`, `resolve_memory_with_proposal` or
/// `resolve_memory_identity` returned
/// it; the lower passes it down unchanged, because GeniusLocusKit and
/// LocusKit match `drawers.id` byte for byte.
pub trait V2MemoryMutationLower: Send + Sync {
    fn mutate(&self, admission: &V2MemoryMutationAdmission, stored_id: &str, mutation: &V2UpdateMutation, note: Option<&str>) -> Result<(), V2LowerFailure>;
    fn withdraw(&self, admission: &V2MemoryMutationAdmission, stored_id: &str, reason: Option<&str>) -> Result<(), V2LowerFailure>;
    /// Tombstones the memory under the caller's unlock
    /// (`admission.maximum_sensitivity`) and reports what happened. The caller
    /// must return `Err` for any estate error; a record above the unlock is
    /// not an error, it is counted in `V2EraseLowerOutcome::skipped_above_unlock`.
    fn erase(&self, admission: &V2MemoryMutationAdmission, stored_id: &str, confirmation: bool, reason: Option<&str>) -> Result<V2EraseLowerOutcome, V2LowerFailure>;
    fn move_memory(&self, admission: &V2MemoryMutationAdmission, stored_id: &str, wing: &str, room: &str) -> Result<(), V2LowerFailure>;
    /// Files the tunnel between the two resolved drawers. `source_stored_id`
    /// and `target_stored_id` are the endpoints' stored ids, and the tunnel's
    /// endpoint columns carry them as stored.
    fn link(&self, admission: &V2MemoryMutationAdmission, request: &V2LinkMemoriesRequest, source_stored_id: &str, target_stored_id: &str) -> Result<Uuid, V2LowerFailure>;
    /// Applies `decision` as `reviewer`: a reject from a caller that is not
    /// the user is an objection, the user's reject a permanent settle.
    fn review(&self, admission: &V2MemoryMutationAdmission, tunnel_id: Uuid, decision: V2TunnelDecision, note: Option<&str>, reviewer: &crate::v2::caller_binding::V2CallerBinding) -> Result<V2TunnelReviewReceipt, V2LowerFailure>;
}
