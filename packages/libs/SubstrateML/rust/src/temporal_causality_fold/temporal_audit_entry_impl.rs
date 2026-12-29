// temporal_causality_fold/temporal_audit_entry_impl.rs
//
// Inherent impl of `TemporalAuditEntry`.

use substrate_types::HLC;

use super::{TemporalAuditEntry, TemporalFieldCoord};

impl TemporalAuditEntry {
    pub fn new(hlc: HLC, field_coords: Vec<TemporalFieldCoord>) -> Self {
        TemporalAuditEntry { hlc, field_coords }
    }
}
