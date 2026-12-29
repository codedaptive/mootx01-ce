//! Shared rows and the entry builder for the audit-log conformance vectors.

use substrate_types::hlc::HLC;

use genius_locus_kit::audit::{
    AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditValue, UnifiedAuditVerb,
};

pub(super) const ROW_A: EntryUUID = EntryUUID([
    0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa,
]);
pub(super) const ROW_B: EntryUUID = EntryUUID([
    0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb,
]);

pub(super) fn entry(
    tier: AuditTier,
    time: i64,
    row: EntryUUID,
    field: &str,
    value: UnifiedAuditValue,
    verb: UnifiedAuditVerb,
) -> UnifiedAuditEntry {
    UnifiedAuditEntry::new(
        tier,
        HLC::new(time, 0, 1),
        verb,
        row,
        field,
        UnifiedAuditValue::Null,
        value,
        None,
    )
}
