//! `write_synthetic_audit_event`: durably appends one grant-lifecycle or sensitivity-unlock audit event.

use persistence_kit::storage::Storage;
use uuid::Uuid;

use crate::audit::{UnifiedAuditValue, UnifiedAuditVerb};
use crate::hydration::SyntheticAuditValueCodec;

/// Durably append one synthetic (grant-lifecycle / sensitivity-unlock)
/// audit event through `storage.audit_log()`, the `_storagekit_audit` seam
/// that `replication::hydrate` and `feed_synthetic_audit_entries` (in `hydration/feed_synthetic_audit_entries.rs`)
/// read back from. `before`/`after` are encoded via `SyntheticAuditValueCodec`
/// into the event's `adjective` (payload) and `provenance` (kind) columns;
/// `operational` is always 0/unused; `field_path` rides in `reason`; the
/// lattice-anchor columns carry no anchor (before NULL, after 0). The caller
/// supplies `hlc`, the stamp it drew from the estate's DrawerStore. `event_id`
/// is a fresh random UUID per call, so the `(event_id, hlc)` idempotency key
/// in `_storagekit_audit` cannot collide two distinct synthetic writes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn write_synthetic_audit_event(
    storage: &dyn Storage,
    estate_uuid: Uuid,
    row_id: Uuid,
    verb: UnifiedAuditVerb,
    field_path: &str,
    before_value: &UnifiedAuditValue,
    after_value: &UnifiedAuditValue,
    hlc: substrate_types::hlc::HLC,
    actor: &str,
) -> persistence_kit::error::StorageResult<()> {
    let (before_kind, before_payload) = SyntheticAuditValueCodec::encode(before_value);
    let (after_kind, after_payload) = SyntheticAuditValueCodec::encode(after_value);
    let event = persistence_kit::audit_log::AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid,
        row_id,
        hlc,
        verb: verb.raw_value().to_string(),
        before_adjective: Some(before_payload),
        before_operational: Some(0),
        before_provenance: Some(before_kind),
        after_adjective: after_payload,
        after_operational: 0,
        after_provenance: after_kind,
        before_lattice_anchor: None,
        after_lattice_anchor: 0,
        before_lattice_qid: None,
        after_lattice_qid: 0,
        actor: actor.to_string(),
        reason: Some(field_path.to_string()),
    };
    storage.audit_log().append(event)
}
