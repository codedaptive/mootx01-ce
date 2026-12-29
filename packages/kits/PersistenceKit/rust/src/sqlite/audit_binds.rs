//! An audit event's values in `AUDIT_COLS` order.

use super::*;

fn opt_int(v: Option<i64>) -> SqlValue {
    v.map(SqlValue::Integer).unwrap_or(SqlValue::Null)
}

pub(super) fn audit_binds(e: &AuditEvent) -> Vec<SqlValue> {
    vec![
        SqlValue::Text(e.event_id.to_string().to_uppercase()),
        SqlValue::Integer(e.hlc.packed() as i64),
        SqlValue::Integer(e.hlc.physical_time),
        SqlValue::Integer(e.hlc.logical_count as i64),
        SqlValue::Integer(e.hlc.node_id as i64),
        SqlValue::Text(e.estate_uuid.to_string().to_uppercase()),
        SqlValue::Text(e.row_id.to_string().to_uppercase()),
        SqlValue::Text(e.verb.clone()),
        opt_int(e.before_adjective),
        opt_int(e.before_operational),
        opt_int(e.before_provenance),
        SqlValue::Integer(e.after_adjective),
        SqlValue::Integer(e.after_operational),
        SqlValue::Integer(e.after_provenance),
        opt_int(e.before_lattice_anchor.map(|v| v as i64)),
        SqlValue::Integer(e.after_lattice_anchor as i64),
        opt_int(e.before_lattice_qid.map(|v| v as i64)),
        SqlValue::Integer(e.after_lattice_qid as i64),
        SqlValue::Text(e.actor.clone()),
        // reason: None persists as NULL; Some(s) persists as TEXT.
        e.reason.as_deref().map(|s| SqlValue::Text(s.to_string())).unwrap_or(SqlValue::Null),
    ]
}
