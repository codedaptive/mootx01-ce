//! Shared HLC and capture-entry builders for the matrix-tier vectors.

use substrate_types::hlc::HLC;

use genius_locus_kit::audit::{
    AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditValue, UnifiedAuditVerb,
};

pub(super) fn hlc(p: i64) -> HLC {
    HLC::new(p, 0, 1)
}

pub(super) fn capture(row: EntryUUID, field: &str, v: UnifiedAuditValue, h: HLC) -> UnifiedAuditEntry {
    UnifiedAuditEntry::new(
        AuditTier::Locus,
        h,
        UnifiedAuditVerb::Capture,
        row,
        field.to_string(),
        UnifiedAuditValue::Null,
        v,
        None,
    )
}
