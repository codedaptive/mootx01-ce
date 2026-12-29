// maintenance_cycle/maintenance_scan.rs
//
// The `MaintenanceScan` struct.

use crate::maintenance_decision::{AgedRow, AuditVerdict, DriftRow};

use super::{NodeInvariantRow, QidPendingRow};

/// The gathered, identity-free scan inputs for one cycle — what the reader
/// seam produces after the estate reads, bitmap predicate, age
/// subtractions, and audit verify the adapter performs. The decision core
/// consumes these directly.
#[derive(Clone, Debug, Default)]
pub struct MaintenanceScan {
    /// The audit verdict when the chain was checked this cycle, else `None`.
    pub audit: Option<AuditVerdict>,
    /// Every live Cluster-A drawer in the estate (accepted included) failing
    /// invariant I-3 (secret AND public).
    pub forbidden_drawer_ids: Vec<String>,
    /// `(id, age_seconds)` for the decay scan: live Cluster-A drawers other
    /// than accepted ones. The reader leaves accepted drawers out
    /// (`EstateMaintenanceReader::scan` does, the only production reader);
    /// any other `MaintenanceSubstrateReader` must too.
    pub aged_active: Vec<AgedRow>,
    /// `(id, tombstone_age_seconds)` for tombstoned drawers.
    pub aged_tombstoned: Vec<AgedRow>,
    /// `(reference_id, source_drift_fraction)` learned-reference observations.
    pub reference_drift: Vec<DriftRow>,
    /// Active drawers with enrichment-status `qid_pending` (provenance bits
    /// 36-41 == 1, cookbook §2.5), capped at `QID_RETRY_SCAN_CAP` rows.
    /// The daemon retries each row via `infer_lattice_anchor`; on success the
    /// status is flipped to `qid_completed` via the sink.
    pub qid_pending_drawers: Vec<QidPendingRow>,
    /// Active drawers' node-tree data for node-tree integrity invariant verification
    /// (I-NT-3 empty parent_node_id).
    pub node_invariant_rows: Vec<NodeInvariantRow>,
}
