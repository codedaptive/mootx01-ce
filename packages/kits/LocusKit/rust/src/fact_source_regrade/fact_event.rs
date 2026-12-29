use super::*;

#[allow(clippy::too_many_arguments)]
#[doc(hidden)]
pub fn fact_event(estate_uuid: uuid::Uuid, id: &str, hlc: HLC, verb: &str, before: (i64, i64, i64), after: (i64, i64, i64),
    anchor: LatticeAnchor, actor: &str, reason: String) -> audit_log::AuditEvent {
    let row_key = row_key_derivation::deterministic_row_key(id);
    audit_log::AuditEvent {
        event_id: uuid::Uuid::from_u128(substrate_lib::audit_gate::content_id(
            estate_uuid.as_u128(),
            substrate_lib::verbs::RowId(row_key.as_u128()),
            &hlc,
            verb,
            after,
            anchor,
        )),
        estate_uuid,
        row_id: row_key,
        hlc,
        verb: verb.to_string(),
        before_adjective: Some(before.0),
        before_operational: Some(before.1),
        before_provenance: Some(before.2),
        after_adjective: after.0,
        after_operational: after.1,
        after_provenance: after.2,
        before_lattice_anchor: Some(anchor.udc_code),
        after_lattice_anchor: anchor.udc_code,
        before_lattice_qid: Some(anchor.qid_pointer),
        after_lattice_qid: anchor.qid_pointer,
        actor: actor.to_string(),
        reason: Some(reason),
    }
}
