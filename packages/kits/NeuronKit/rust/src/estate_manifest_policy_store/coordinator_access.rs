// estate_manifest_policy_store/coordinator_access.rs
//
// The `CoordinatorAccess` trait.

use genius_locus_kit::EstateCoordinator;

/// How a manifest-backed policy store reaches the estate coordinator.
///
/// `Arc<Mutex<EstateCoordinator>>` locks for each call; `&EstateCoordinator`
/// serves a caller that already holds the coordinator guard.
pub trait CoordinatorAccess {
    /// Run `f` against the coordinator, or return `None` when it cannot be
    /// reached (a poisoned lock).
    fn with_coordinator<R>(&self, f: impl FnOnce(&EstateCoordinator) -> R) -> Option<R>;
}
