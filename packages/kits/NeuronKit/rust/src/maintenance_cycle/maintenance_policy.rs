// maintenance_cycle/maintenance_policy.rs
//
// The `MaintenancePolicy` struct.

use serde::{Deserialize, Serialize};

/// Maintenance health-scan parameters the cycle reads (NEURONKIT_SPEC § 5 B-4a).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MaintenancePolicy {
    /// Tick cadence in milliseconds (default 300_000 / 5 minutes).
    pub tick_interval_ms: i64,
    /// How often the audit chain is re-verified, in milliseconds
    /// (default 300_000 / 5 minutes).
    pub audit_check_interval_ms: i64,
    /// Age past which an active drawer is a decay candidate, in seconds
    /// (default 2_592_000 / 30 days).
    pub decay_window_seconds: f64,
    /// Grace period past which a tombstoned drawer is an expunge candidate,
    /// in seconds (default 604_800 / 7 days).
    pub tombstone_grace_seconds: f64,
    /// LearnedReference source-drift threshold (default 0.25).
    pub by_reference_drift_threshold: f32,
}
