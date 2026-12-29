// temporal_causality_fold/temporal_audit_entry.rs
//
// `TemporalAuditEntry`: One entry presented to TemporalCausalityFold; only capture/expunge verb
// entries with non-empty field coords contribute to T.

use substrate_types::HLC;

use super::TemporalFieldCoord;

/// One entry presented to TemporalCausalityFold; only capture/expunge verb
/// entries with non-empty field coords contribute to T.
#[derive(Debug, Clone)]
pub struct TemporalAuditEntry {
    /// HLC of the event — used for ordering and minute-delta math.
    pub hlc: HLC,
    /// Field-value coordinate set for this entry.
    pub field_coords: Vec<TemporalFieldCoord>,
}
