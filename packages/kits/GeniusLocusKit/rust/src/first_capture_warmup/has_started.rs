//! Test seam: whether the warm-up load has been spawned in this process.

use std::sync::atomic::Ordering;

use super::phase::{NOT_STARTED, PHASE};

/// True once `start_once` has spawned the load in this process.
pub fn has_started() -> bool {
    PHASE.load(Ordering::Acquire) != NOT_STARTED
}
