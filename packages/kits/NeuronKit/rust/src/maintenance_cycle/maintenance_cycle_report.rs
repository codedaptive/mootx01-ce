// maintenance_cycle/maintenance_cycle_report.rs
//
// The `MaintenanceCycleReport` struct.

use super::{ProposeFrameOut, MaintenanceDiaryEntry};

/// What one maintenance cycle did (`MaintenanceCycleReport`).
#[derive(Clone, Debug, PartialEq)]
pub struct MaintenanceCycleReport {
    /// The daily duty is due; scoped callers must detach and run it after releasing reader locks.
    pub health_duty_due: bool,
    pub audit_checked: bool,
    pub proposals_emitted: Vec<ProposeFrameOut>,
    pub decay_candidates: usize,
    pub tombstone_candidates: usize,
    pub by_reference_drifts: usize,
    pub suppressed_duplicates: usize,
    pub diary_entry: MaintenanceDiaryEntry,
    // ── QID-pending enrichment retry telemetry ────────
    /// Drawers with enrichment-status `qid_pending` that the daemon
    /// attempted to retry this cycle (capped at `QID_RETRY_SCAN_CAP`).
    /// Emitted as `neuronkit.enrichment.qid_retry`.
    pub qid_retried: usize,
    /// Retried drawers for which Q-ID resolution succeeded (enrichment
    /// status flipped to `qid_completed`). Emitted as
    /// `neuronkit.enrichment.qid_resolved`.
    pub qid_resolved: usize,
    /// Retried drawers that deterministic re-inference could not resolve and
    /// for which the daemon therefore filed an enrichment proposal and flipped
    /// the status to the terminal in-workflow state `qid_proposed`. These leave
    /// the retry backlog. Emitted as `neuronkit.enrichment.qid_proposed`.
    pub qid_proposed: usize,
    /// Retried drawers that remain `qid_pending` after this cycle SOLELY
    /// because the substrate write failed (a real runtime failure) — never a
    /// deterministic re-inference miss, which now terminates as `qid_proposed`.
    /// Emitted as `neuronkit.enrichment.qid_still_pending`.
    pub qid_still_pending: usize,
    // ── node-tree invariant verification telemetry ────────────────
    /// Number of node-tree invariant violations detected this
    /// cycle: drawers with an empty parent_node_id (I-NT-3). Emitted as
    /// `neuronkit.node_invariant.violations`.
    pub node_invariant_violations: usize,
}
