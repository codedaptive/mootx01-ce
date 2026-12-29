//! Test helpers for the incremental replication tests: the audit-event builder.

use crate::audit_log::AuditEvent;
use substrate_types::hlc::HLC;
use uuid::Uuid;

pub fn make_audit_event(estate_id: Uuid, row_id: Uuid, physical_time: i64) -> AuditEvent {
    AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: estate_id,
        row_id,
        hlc: HLC::new(physical_time, 0, 1),
        verb: "capture".into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 0,
        after_operational: 0,
        after_provenance: 0,
        before_lattice_anchor: None,
        after_lattice_anchor: 0, before_lattice_qid: None, after_lattice_qid: 0,
        actor: "test".into(),
        reason: None,
    }
}
