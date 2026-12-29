use std::sync::{Mutex, MutexGuard, PoisonError};

use genius_locus_kit::coordinator::EstateCoordinator;

pub(crate) fn lock_coordinator(coordinator: &Mutex<EstateCoordinator>) -> MutexGuard<'_, EstateCoordinator> {
    coordinator.lock().unwrap_or_else(PoisonError::into_inner)
}
