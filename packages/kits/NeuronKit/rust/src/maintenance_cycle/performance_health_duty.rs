// maintenance_cycle/performance_health_duty.rs
//
// The `PerformanceHealthDuty` trait.

/// Seam for the maintenance daemon's daily timing-derivation performance-health
/// duty (NEURONKIT_SPEC § 12.6.1 performance-health extension).
///
/// Injected into `MaintenanceDaemon` via `with_duty()`. The daemon calls
/// `run_health_duty(watermark_ms, now_epoch_secs)` once per 24 h (gated on
/// `last_performance_health_epoch_secs`). Each call pages the estate audit log
/// from the watermark, derives INGEST and CYCLE timing samples, and emits them
/// via the existing Intellectus path. Returns the new watermark (HLC physical-time
/// ms of the last event consumed) or an error.
///
/// Failures are caught and reported by the daemon as the
/// `neuronkit.perf_health.duty_error` metric — they do not abort the cycle.
/// `None` (`with_duty` never called) safely disables the duty.
/// `Send` is required: the daemon travels into the governor's worker thread
/// (see aria-mcp autonomic_governor_tests), so any duty implementation must
/// be movable across threads with it.
pub trait PerformanceHealthDuty: Send {
    /// Run the daily timing-derivation health duty.
    ///
    /// - `watermark_ms`: HLC physical-time watermark (epoch ms). 0 = start of log.
    /// - `now_epoch_secs`: deterministic timestamp from the caller.
    /// - Returns: new watermark (physical-time ms of the last event consumed).
    fn run_health_duty(
        &mut self,
        watermark_ms: i64,
        now_epoch_secs: f64,
    ) -> Result<i64, Box<dyn std::error::Error>>;
}
