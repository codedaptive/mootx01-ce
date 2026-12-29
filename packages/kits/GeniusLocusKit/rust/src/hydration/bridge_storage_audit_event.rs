// hydration/bridge_storage_audit_event.rs — bridges a stored `_storagekit_audit` row through
// `bridge_audit_event`.

use crate::audit::UnifiedAuditEntry;
use super::bridge_audit_event;
/// Storage-wide replay uses the same semantic bridge as per-drawer replay.
/// It includes synthetic audit rows and does not hydrate Drawer bodies.
pub(crate) fn bridge_storage_audit_event(e: &persistence_kit::AuditEvent) -> Vec<UnifiedAuditEntry> {
    use substrate_types::{audit_event::AuditEvent, row::RowId, lattice_anchor::LatticeAnchor};
    bridge_audit_event(&AuditEvent {
        event_id: e.event_id.as_u128(), estate_uuid: e.estate_uuid.as_u128(),
        row_id: RowId(e.row_id.as_u128()), hlc: e.hlc, verb: e.verb.clone(),
        before_bitmaps: match (e.before_adjective, e.before_operational, e.before_provenance) {
            (Some(a), Some(o), Some(p)) => Some((a,o,p)), _ => None
        },
        after_bitmaps: (e.after_adjective, e.after_operational, e.after_provenance),
        before_lattice_anchor: e.before_lattice_anchor.map(|a| LatticeAnchor::new(a,e.before_lattice_qid.unwrap_or(0))),
        after_lattice_anchor: LatticeAnchor::new(e.after_lattice_anchor,e.after_lattice_qid),
        actor: e.actor.clone(), reason: e.reason.clone(),
    })
}
