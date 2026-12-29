// maintenance_cycle/qid_pending_row.rs
//
// The `QidPendingRow` struct.

/// One active drawer whose enrichment status is `qid_pending`, extracted by
/// the reader seam for the QID-pending retry batch. The daemon
/// calls `infer_lattice_anchor(content)` and, on success (wikidata_qid != None),
/// calls `MaintenanceProposalSink::update_enrichment_status` to flip the status
/// bits to `qid_completed`. The `provenance` value is the full current bitmap
/// so the daemon can construct the new value without re-reading.
///
/// B-10a: the reader seam returns these rows through an internal maintenance
/// read — no trace_limit, no recall-trace rows written.
#[derive(Clone, Debug)]
pub struct QidPendingRow {
    /// The drawer's stable row ID.
    pub id: String,
    /// The drawer's text content, passed to `infer_lattice_anchor` on retry.
    pub content: String,
    /// The drawer's current full provenance bitmap (bits 36-41 == 1, QidPending).
    pub provenance: i64,
}
