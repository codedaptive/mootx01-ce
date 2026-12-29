// maintenance_cycle/maintenance_daemon_state.rs
//
// The `MaintenanceDaemonState` struct.

use serde::{Deserialize, Serialize};

/// The maintenance daemon's across-cycle state, captured for persistence so a
/// restart continues instead of repeating suppressed proposals or resetting its
/// counters. `proposed_keys` is a SORTED Vec so the serialized
/// manifest value is byte-stable. `last_fire_epoch_secs` is the scan-tick
/// baseline, and `last_audit_check_epoch_secs` is the audit-check cadence,
/// tracked independently of the scan tick (NEURONKIT_SPEC § 9 C-4).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MaintenanceDaemonState {
    pub last_fire_epoch_secs: Option<f64>,
    pub last_audit_check_epoch_secs: Option<f64>,
    pub proposed_keys: Vec<String>,
    pub cycle_count: i64,
    /// When the daily timing-derivation health duty last ran, epoch seconds.
    /// `None` = never run.
    /// `#[serde(default)]` lets states serialized before this field load cleanly.
    #[serde(default)]
    pub last_performance_health_epoch_secs: Option<f64>,
    /// HLC physical-time watermark (epoch ms) for the audit-log page cursor.
    /// 0 = start from the beginning of the log (first run or reset).
    #[serde(default)]
    pub performance_health_watermark_ms: i64,
}
