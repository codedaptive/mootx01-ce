// hydration/synthetic_entry_from_substrate_event.rs — decodes a synthetic substrate audit event into its
// single unified entry.

use crate::audit::{AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditValue, UnifiedAuditVerb};
use super::SyntheticAuditValueCodec;
/// Build the single `UnifiedAuditEntry` a synthetic (grant/sensitivity)
/// `substrate_types::AuditEvent` represents — the per-drawer-walk path
/// (`bridge_audit_event`). Reached only for `SensitivityReadUnderGrant`
/// in practice (the only synthetic verb whose `row_id` is a real drawer id,
/// so it is the only one a per-drawer `audit_trail` walk can surface); the
/// other five synthetic verbs use a non-drawer synthetic id and are instead
/// recovered by `feed_synthetic_audit_entries`, which reads
/// `_storagekit_audit` directly.
pub(super) fn synthetic_entry_from_substrate_event(
    event: &substrate_types::audit_event::AuditEvent,
    verb: UnifiedAuditVerb,
) -> UnifiedAuditEntry {
    let row_uuid: u128 = event.row_id.0;
    let entry_uuid = EntryUUID(row_uuid.to_be_bytes());
    let before = match event.before_bitmaps {
        Some((adjective, _operational, provenance)) => {
            SyntheticAuditValueCodec::decode(provenance, adjective)
        }
        None => UnifiedAuditValue::Null,
    };
    let (after_adj, _after_op, after_prov) = event.after_bitmaps;
    let after = SyntheticAuditValueCodec::decode(after_prov, after_adj);
    UnifiedAuditEntry::new(
        AuditTier::Locus,
        event.hlc,
        verb,
        entry_uuid,
        event.reason.clone().unwrap_or_default(),
        before,
        after,
        None,
    )
}
