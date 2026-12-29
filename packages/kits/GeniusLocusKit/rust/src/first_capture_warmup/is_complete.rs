//! Test seam: whether the warm-up load has finished in this process.

use std::sync::atomic::Ordering;

use super::phase::{COMPLETE, PHASE};

/// True once the spawned load has finished.
pub fn is_complete() -> bool {
    PHASE.load(Ordering::Acquire) == COMPLETE
}
