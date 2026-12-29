// Shared setup for theorems_tests: the HLC step, the deterministic row id and
// the Locus-tier audit entry builder.

use substrate_types::hlc::HLC;

use genius_locus_kit::audit::{
    AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditValue, UnifiedAuditVerb,
};

// MARK: - Helpers

pub(super) fn hlc(step: i64) -> HLC {
    HLC::new(step, 0, 1)
}

/// Build a deterministic 16-byte row id from an index. Tests use this
/// rather than a real UUID generator so the inputs are reproducible
/// across runs and side-by-side with the Swift fixture.
pub(super) fn row(index: u16) -> EntryUUID {
    let mut bytes = [0u8; 16];
    bytes[0] = (index & 0xFF) as u8;
    bytes[1] = ((index >> 8) & 0xFF) as u8;
    EntryUUID(bytes)
}

pub(super) fn entry(
    step: i64,
    verb: UnifiedAuditVerb,
    row: EntryUUID,
    field_path: &str,
    after: UnifiedAuditValue,
) -> UnifiedAuditEntry {
    UnifiedAuditEntry::new(
        AuditTier::Locus,
        hlc(step),
        verb,
        row,
        field_path.to_string(),
        UnifiedAuditValue::Null,
        after,
        None,
    )
}
