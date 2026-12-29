// estate_manifest_policy_store/coordinator_access_for_ref.rs
//
// `CoordinatorAccess` for `&EstateCoordinator`.

use genius_locus_kit::EstateCoordinator;

use super::CoordinatorAccess;

impl CoordinatorAccess for &EstateCoordinator {
    /// Call `f` on the borrowed coordinator without locking: the caller
    /// already holds the guard.
    fn with_coordinator<R>(&self, f: impl FnOnce(&EstateCoordinator) -> R) -> Option<R> {
        Some(f(self))
    }
}
