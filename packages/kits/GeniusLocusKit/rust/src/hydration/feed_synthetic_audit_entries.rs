// hydration/feed_synthetic_audit_entries.rs — recovers the synthetic audit entries straight from
// `_storagekit_audit`.

use persistence_kit::storage::Storage;
use crate::audit::{AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb};
use super::verb_from_str::verb_from_str;
use super::{is_synthetic_verb, SyntheticAuditValueCodec};
/// Same decode as `synthetic_entry_from_substrate_event`, but reading
/// directly off a durably-stored `persistence_kit::audit_log::AuditEvent`
/// (the flat `_storagekit_audit` row shape) rather than the LocusKit
/// per-drawer substrate `AuditEvent`. Used by `feed_synthetic_audit_entries`,
/// which bypasses the per-drawer walk entirely (there is no drawer to walk
/// from for a grant id or a denial's synthetic id).
fn synthetic_entry_from_pk_event(
    event: &persistence_kit::audit_log::AuditEvent,
    verb: UnifiedAuditVerb,
) -> UnifiedAuditEntry {
    let entry_uuid = EntryUUID(event.row_id.as_u128().to_be_bytes());
    let before = match (event.before_adjective, event.before_provenance) {
        (Some(payload), Some(kind)) => SyntheticAuditValueCodec::decode(kind, payload),
        _ => UnifiedAuditValue::Null,
    };
    let after = SyntheticAuditValueCodec::decode(event.after_provenance, event.after_adjective);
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

/// Recover grant-lifecycle and sensitivity-unlock audit entries directly
/// from durable storage, bypassing the per-drawer walk.
///
/// `feed_audit_log_from_estate` walks `estate.all_drawers()` and
/// pulls each drawer's `audit_trail` — but five of the six synthetic verbs
/// (`GrantIssued`/`GrantRevoked`/`SensitivityGrantIssued`/
/// `SensitivityGrantDenied`/`SensitivityGrantRevoked`) are keyed on a
/// synthetic grant/denial id, not any drawer's row id, so no per-drawer
/// walk can reach them. This reads `_storagekit_audit` directly, paging by
/// HLC cursor, and decodes only the synthetic-verb rows into `log`.
/// Idempotent: `UnifiedAuditLog::add` is content-addressed, so an entry
/// already fed by the per-drawer walk (`SensitivityReadUnderGrant`, whose
/// row_id IS a real drawer id) is a G-Set no-op here, not a duplicate.
///
/// NOTE: this covers only the six synthetic verbs. The per-drawer walk still
/// supplies every other verb; a direct `AuditLog::iterate` path for all verbs
/// would be a broader performance and architecture change.
pub(crate) fn feed_synthetic_audit_entries(
    storage: &dyn Storage,
    log: &mut UnifiedAuditLog,
) -> persistence_kit::error::StorageResult<()> {
    // Paginate with an HLC cursor. `iterate` returns HLC-ascending rows and
    // enforces the page limit, so one call cannot return every row. Loop until
    // a short page signals the end, advancing the cursor past the last HLC.
    const PAGE: usize = 10_000;
    let mut after: Option<substrate_types::hlc::HLC> = None;
    loop {
        let page = storage.audit_log().iterate(after, None, PAGE)?;
        if page.is_empty() {
            break;
        }
        for event in &page {
            let verb = verb_from_str(&event.verb);
            if is_synthetic_verb(verb) {
                log.add(synthetic_entry_from_pk_event(event, verb));
            }
        }
        if page.len() < PAGE {
            break;
        }
        after = page.last().map(|e| e.hlc);
    }
    Ok(())
}
