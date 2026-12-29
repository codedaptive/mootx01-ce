// maintenance_cycle/deferred_health_duty.rs
//
// The `DeferredHealthDuty` struct.

use super::PerformanceHealthDuty;

/// A detached duty owns its cycle identity and runs without daemon/reader locks.
pub(crate) struct DeferredHealthDuty {
    pub(super) duty: Box<dyn PerformanceHealthDuty>,
    pub(super) watermark_ms: i64,
    pub(super) now_epoch_secs: f64,
    pub(super) cycle: i64,
}
