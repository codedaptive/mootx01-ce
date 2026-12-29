//! Conversion between the substrate and PersistenceKit audit events.
use super::*;

/// Convert the substrate gate's AuditEvent to PersistenceKit's flattened
/// AuditEvent for append. The Rust crate has its own flat type, so the
/// conversion lives here. Field-for-field, ids as u128 → Uuid. reason is threaded through.
pub(crate) fn pk_audit_event_from(e: &substrate_lib::verbs::AuditEvent) -> PkAuditEvent {
    PkAuditEvent {
        event_id: Uuid::from_u128(e.event_id),
        estate_uuid: Uuid::from_u128(e.estate_uuid),
        row_id: Uuid::from_u128(e.row_id.0),
        hlc: e.hlc,
        verb: e.verb.clone(),
        before_adjective: e.before_bitmaps.map(|b| b.0),
        before_operational: e.before_bitmaps.map(|b| b.1),
        before_provenance: e.before_bitmaps.map(|b| b.2),
        after_adjective: e.after_bitmaps.0,
        after_operational: e.after_bitmaps.1,
        after_provenance: e.after_bitmaps.2,
        before_lattice_anchor: e.before_lattice_anchor.map(|a| a.udc_code),
        after_lattice_anchor: e.after_lattice_anchor.udc_code,
        before_lattice_qid: e.before_lattice_anchor.map(|a| a.qid_pointer),
        after_lattice_qid: e.after_lattice_anchor.qid_pointer,
        actor: e.actor.clone(),
        // reason is threaded from the verb call site through the substrate
        // AuditEvent and forwarded here to PersistenceKit's flat type.
        reason: e.reason.clone(),
    }
}

/// Convert a PersistenceKit flat AuditEvent (as read from the audit log)
/// back to the substrate verbs::AuditEvent the AuditLogFold consumes.
/// Inverse of `pk_audit_event_from`. before_* fields are all-or-nothing (a
/// snapshot event either has a prior or is the first event), mirrored here.
pub(crate) fn substrate_audit_event_from(e: &PkAuditEvent) -> substrate_lib::verbs::AuditEvent {
    let before = match (
        e.before_adjective,
        e.before_operational,
        e.before_provenance,
    ) {
        (Some(a), Some(o), Some(p)) => Some((a, o, p)),
        _ => None,
    };
    substrate_lib::verbs::AuditEvent {
        event_id: e.event_id.as_u128(),
        estate_uuid: e.estate_uuid.as_u128(),
        row_id: substrate_lib::verbs::RowId(e.row_id.as_u128()),
        hlc: e.hlc,
        verb: e.verb.clone(),
        before_bitmaps: before,
        after_bitmaps: (e.after_adjective, e.after_operational, e.after_provenance),
        before_lattice_anchor: e.before_lattice_anchor.map(|a| {
            substrate_lib::verbs::LatticeAnchor::new(a, e.before_lattice_qid.unwrap_or(0))
        }),
        after_lattice_anchor: substrate_lib::verbs::LatticeAnchor::new(
            e.after_lattice_anchor,
            e.after_lattice_qid,
        ),
        actor: e.actor.clone(),
        // reason is threaded back through the conversion for full round-trip fidelity.
        reason: e.reason.clone(),
    }
}
