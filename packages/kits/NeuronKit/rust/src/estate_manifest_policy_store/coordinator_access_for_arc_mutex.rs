// estate_manifest_policy_store/coordinator_access_for_arc_mutex.rs
//
// `CoordinatorAccess` for `Arc<Mutex<EstateCoordinator>>`.

use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateCoordinator;

use super::CoordinatorAccess;

impl CoordinatorAccess for Arc<Mutex<EstateCoordinator>> {
    /// Lock the shared coordinator for the duration of `f`. A poisoned lock
    /// yields `None`.
    fn with_coordinator<R>(&self, f: impl FnOnce(&EstateCoordinator) -> R) -> Option<R> {
        self.lock().ok().map(|guard| f(&guard))
    }
}
