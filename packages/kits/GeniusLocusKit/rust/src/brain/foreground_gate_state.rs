use std::sync::atomic::{AtomicI64, AtomicUsize};

/// The foreground calls in flight and the latest instant one left (`i64::MIN` until one leaves with a time).
#[derive(Debug)]
pub(crate) struct ForegroundGateState {
    pub(crate) in_flight: AtomicUsize,
    pub(crate) last_left_millis: AtomicI64,
}

impl Default for ForegroundGateState {
    fn default() -> Self {
        Self { in_flight: AtomicUsize::new(0), last_left_millis: AtomicI64::new(i64::MIN) }
    }
}
