//! The process-wide warm-up phase shared by `start_once` and the test seams.

use std::sync::atomic::AtomicU8;

/// Warm-up lifecycle: not started, running, or complete.
pub(super) const NOT_STARTED: u8 = 0;
pub(super) const RUNNING: u8 = 1;
pub(super) const COMPLETE: u8 = 2;

pub(super) static PHASE: AtomicU8 = AtomicU8::new(NOT_STARTED);
