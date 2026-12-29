// maintenance_cycle/maintenance_proposal_sink.rs
//
// The `MaintenanceProposalSink` trait.

use super::{ProposeFrameOut, MaintenanceDiaryEntry};

/// Write seam: emit a proposal, record the cycle diary, and (for the QID-
/// pending retry batch) update a drawer's enrichment-status provenance bits.
///
/// The `update_enrichment_status` method is the ONLY write the daemon is
/// permitted to make to a drawer's provenance. It changes only enrichment status:
/// `new_provenance` is the caller-computed full 64-bit value with bits 36-41
/// set to `qid_completed` (2) or `qid_proposed` (4); no other bits are changed. The Rust production adapter
/// writes through GLK `update_enrichment_status`.
pub trait MaintenanceProposalSink {
    /// Write one remediation proposal. `Ok(())` means the proposal is written;
    /// `Err` carries the reason it was refused or failed.
    fn propose(&mut self, frame: ProposeFrameOut) -> Result<(), String>;
    fn record_cycle_diary(&mut self, entry: MaintenanceDiaryEntry);
    /// Update a drawer's provenance bitmap after a QID-pending retry.
    /// Bits 36-41 are `qid_completed` (2) when `infer_lattice_anchor`
    /// resolves a Q-ID, or `qid_proposed` (4) after an unresolved retry files
    /// an enrichment proposal; all other bits match the row's prior value.
    /// `now_epoch_secs` is the deterministic cycle timestamp.
    fn update_enrichment_status(
        &mut self,
        row_id: &str,
        new_provenance: i64,
        now_epoch_secs: f64,
    );
}
