// maintenance_cycle/maintenance_daemon.rs
//
// The `MaintenanceDaemon` struct.

use super::{MaintenancePolicy, PerformanceHealthDuty};

/// The maintenance daemon's across-cycle state and cycle driver. The async and
/// timer machinery is the runtime's concern, not this type's.
pub struct MaintenanceDaemon {
    pub policy: MaintenancePolicy,
    pub(super) proposed_keys: std::collections::BTreeSet<String>,
    pub(super) cycle_count: i64,
    /// Epoch-seconds timestamp of the last `pump` fire, or `None` on first
    /// call. Used by `pump` for interval gating — the daemon never reads the
    /// system clock; the caller injects `now`.
    pub(super) last_fire_epoch_secs: Option<f64>,
    /// Epoch-seconds timestamp of the last audit-chain integrity check, or `None`
    /// before the first check. The audit check runs on its own cadence
    /// (`policy.audit_check_interval_ms`), tracked independently of the scan tick
    /// so a slow full-chain verify need not run every cycle (NEURONKIT_SPEC § 9 C-4).
    pub(super) last_audit_check_epoch_secs: Option<f64>,
    /// Optional daily timing-derivation health duty. Fires once per 24 h
    /// (`HEALTH_DUTY_CADENCE_SECS`). `None` safely disables the duty (test
    /// daemons, estates without timing markers).
    pub(super) performance_health_duty: Option<Box<dyn PerformanceHealthDuty>>,
    /// When the health duty last ran, epoch seconds. `None` = never run.
    /// Persisted in daemon state.
    pub(super) last_performance_health_epoch_secs: Option<f64>,
    /// HLC physical-time watermark (epoch ms) for audit-log paging.
    /// 0 = start from the beginning.
    pub(super) performance_health_watermark_ms: i64,
}
