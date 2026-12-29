use rusqlite::types::Value;
use rusqlite::{params, Connection};


const RESERVE12_ESTATE: &str = "0000000A-0000-4000-A000-000000000001";
pub(super) const RESERVE12_ROW_1: &str = "0000000A-0000-4000-8000-000000000001";
pub(super) const RESERVE12_ROW_2: &str = "0000000A-0000-4000-8000-000000000002";
pub(super) const RESERVE12_EVENT_1: &str = "0000000A-0000-4000-9000-00000000E001";
pub(super) const RESERVE12_EVENT_2: &str = "0000000A-0000-4000-9000-00000000E002";
const RESERVE12_ACTOR: &str = "reserve12-fixture";

pub(super) const RESERVE12_PACKED_1: i64 = 504_407_456_800_378_880;
pub(super) const RESERVE12_PACKED_2: i64 = 144_116_287_587_483_690;

pub(super) const RESERVE12_LEGACY_COLUMNS: [&str; 17] = [
    "actor",
    "after_adj",
    "after_op",
    "after_pv",
    "after_qid",
    "after_udc",
    "before_adj",
    "before_op",
    "before_pv",
    "before_qid",
    "before_udc",
    "estate_uuid",
    "event_id",
    "hlc",
    "reason",
    "row_id",
    "verb",
];

#[derive(Debug, PartialEq)]
pub(super) struct Reserve12Row {
    pub(super) row_id: String,
    estate: String,
    pub(super) verb: String,
    pub(super) actor: String,
    pub(super) reason: Option<String>,
    pub(super) hlc: Value,
    pub(super) before: Vec<Option<i64>>,
    after: Vec<Option<i64>>,
}

pub(super) fn reserve12_row(conn: &Connection, event: &str) -> Reserve12Row {
    conn.query_row(
        r#"SELECT "row_id", "estate_uuid", "verb", "actor", "reason", "hlc",
                  "before_adj", "before_op", "before_pv", "before_udc", "before_qid",
                  "after_adj", "after_op", "after_pv", "after_udc", "after_qid"
           FROM "_storagekit_audit" NOT INDEXED WHERE "event_id" = ?1"#,
        params![event],
        |r| {
            Ok(Reserve12Row {
                row_id: r.get(0)?,
                estate: r.get(1)?,
                verb: r.get(2)?,
                actor: r.get(3)?,
                reason: r.get(4)?,
                hlc: r.get(5)?,
                before: (6_usize..11).map(|i| r.get::<_, Option<i64>>(i)).collect::<rusqlite::Result<Vec<_>>>()?,
                after: (11_usize..16).map(|i| r.get::<_, Option<i64>>(i)).collect::<rusqlite::Result<Vec<_>>>()?,
            })
        },
    )
    .expect("the RESERVE12 row")
}

pub(super) fn reserve12_expected(row_id: &str, packed: i64) -> Reserve12Row {
    Reserve12Row {
        row_id: row_id.to_owned(),
        estate: RESERVE12_ESTATE.to_owned(),
        verb: "insert".to_owned(),
        actor: RESERVE12_ACTOR.to_owned(),
        reason: None,
        hlc: Value::Integer(packed),
        before: vec![None; 5],
        after: vec![Some(0); 5],
    }
}

pub(super) fn reserve12_tuple(conn: &Connection, event: &str) -> (Value, Option<i64>, Option<i64>, Option<i64>) {
    conn.query_row(
        r#"SELECT "hlc", "physical_time", "logical_count", "node_id" FROM "_storagekit_audit" NOT INDEXED WHERE "event_id" = ?1"#,
        params![event],
        |r| Ok((r.get::<_, Value>(0)?, r.get::<_, Option<i64>>(1)?, r.get::<_, Option<i64>>(2)?, r.get::<_, Option<i64>>(3)?)),
    )
    .expect("the RESERVE12 tuple")
}

pub(super) fn reserve12_rowid(conn: &Connection, event: &str) -> i64 {
    conn.query_row(r#"SELECT rowid FROM "_storagekit_audit" NOT INDEXED WHERE "event_id" = ?1"#, params![event], |r| {
        r.get(0)
    })
    .expect("the RESERVE12 rowid")
}
