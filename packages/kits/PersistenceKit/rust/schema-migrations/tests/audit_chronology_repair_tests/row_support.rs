use persistence_kit::audit_log::AuditEvent;
use rusqlite::types::Value;
use rusqlite::{params, Connection};
use substrate_types::hlc::HLC;
use uuid::Uuid;

pub(super) fn at(physical_time: i64, logical_count: i32, node_id: i32) -> HLC {
    HLC { physical_time, logical_count, node_id }
}

pub(super) fn packed(h: HLC) -> i64 {
    h.packed() as i64
}

fn text(id: Uuid) -> String {
    id.to_string().to_uppercase()
}

#[derive(Clone, Copy)]
pub(super) struct Stored {
    pub(super) hlc: Option<i64>,
    pub(super) physical: Option<i64>,
    pub(super) logical: Option<i64>,
    pub(super) node: Option<i64>,
}

impl Stored {
    pub(super) fn of(h: HLC) -> Self {
        Self {
            hlc: Some(packed(h)),
            physical: Some(h.physical_time),
            logical: Some(h.logical_count as i64),
            node: Some(h.node_id as i64),
        }
    }
}

pub(super) fn expected_stored(h: HLC) -> (Option<i64>, Option<i64>, Option<i64>, Option<i64>) {
    let s = Stored::of(h);
    (s.hlc, s.physical, s.logical, s.node)
}

pub(super) fn insert_legacy(conn: &Connection, hlc: impl rusqlite::ToSql) -> (Uuid, Uuid) {
    let (event, row) = (Uuid::new_v4(), Uuid::new_v4());
    conn.execute(
        r#"INSERT INTO "_storagekit_audit"
           ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
           VALUES (?1, ?2, ?3, ?4, 'capture', 0, 0, 0, 0, 0, 'tester')"#,
        params![event.to_string(), hlc, text(Uuid::nil()), text(row)],
    )
    .expect("insert a legacy audit row");
    (event, row)
}

pub(super) fn insert_stored(conn: &Connection, s: Stored) -> (Uuid, Uuid) {
    let (event, row) = (Uuid::new_v4(), Uuid::new_v4());
    conn.execute(
        r#"INSERT INTO "_storagekit_audit"
           ("event_id", "hlc", "physical_time", "logical_count", "node_id", "estate_uuid", "row_id", "verb",
            "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
           VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'capture', 0, 0, 0, 0, 0, 'tester')"#,
        params![event.to_string(), s.hlc, s.physical, s.logical, s.node, text(Uuid::nil()), text(row)],
    )
    .expect("insert an audit row with its components");
    (event, row)
}

pub(super) fn insert_with_packed(conn: &Connection, hlc: Value) -> Uuid {
    let (event, row) = (Uuid::new_v4(), Uuid::new_v4());
    conn.execute(
        r#"INSERT INTO "_storagekit_audit"
           ("event_id", "hlc", "physical_time", "logical_count", "node_id", "estate_uuid", "row_id", "verb",
            "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
           VALUES (?1, ?2, 5, 1, 1, ?3, ?4, 'capture', 0, 0, 0, 0, 0, 'tester')"#,
        params![event.to_string(), hlc, text(Uuid::nil()), text(row)],
    )
    .expect("insert an audit row with a non-INTEGER packed hlc");
    event
}

pub(super) fn event_at(h: HLC) -> AuditEvent {
    AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: Uuid::nil(),
        row_id: Uuid::new_v4(),
        hlc: h,
        verb: "capture".into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 0,
        after_operational: 0,
        after_provenance: 0,
        before_lattice_anchor: None,
        after_lattice_anchor: 0,
        before_lattice_qid: None,
        after_lattice_qid: 0,
        actor: "tester".into(),
        reason: None,
    }
}
