// maintenance_decision/inputs.rs
//
// The `Inputs` struct.

use std::collections::BTreeSet;

use super::{AuditVerdict, AgedRow, DriftRow};

/// Inputs to one maintenance cycle decision (steps 0-4). Grouped into a
/// struct so the call site stays readable.
pub struct Inputs<'a> {
    pub audit: Option<AuditVerdict>,
    /// Ids of active drawers failing invariant I-3 (secret sensitivity AND
    /// public exportability); each is one discipline-violation candidate.
    pub forbidden_drawer_ids: &'a [String],
    /// `(id, age_seconds)` for live Cluster-A drawers other than accepted
    /// ones; a row past `decay_window_seconds` (strict) is a
    /// decay candidate.
    pub aged_active: &'a [AgedRow],
    pub decay_window_seconds: f64,
    pub aged_tombstoned: &'a [AgedRow],
    pub tombstone_grace_seconds: f64,
    pub reference_drift: &'a [DriftRow],
    pub by_reference_drift_threshold: f32,
    pub already_proposed_keys: &'a BTreeSet<String>,
}
