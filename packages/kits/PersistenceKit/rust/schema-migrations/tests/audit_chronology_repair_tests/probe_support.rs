use rusqlite::types::Value;
use rusqlite::{params, Connection};
use uuid::Uuid;

pub(super) fn index_entries(conn: &Connection, index: &str) -> Vec<(i64, Value, Value, Value)> {
    let sql = format!(r#"SELECT rowid, "physical_time", "logical_count", "node_id" FROM "_storagekit_audit" INDEXED BY "{index}""#);
    let mut stmt = conn.prepare(&sql).expect("prepare the index projection");
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, Value>(1)?,
                r.get::<_, Value>(2)?,
                r.get::<_, Value>(3)?,
            ))
        })
        .expect("query the index projection");
    rows.map(|row| row.expect("index row")).collect()
}

pub(super) fn literal_entries(conn: &Connection, index: &str) -> usize {
    index_entries(conn, index).iter().filter(|entry| matches!(entry.1, Value::Text(_))).count()
}

pub(super) fn mismatches(conn: &Connection, index: &str, columns: &str) -> i64 {
    let covering = format!(r#"SELECT {columns} FROM "_storagekit_audit" INDEXED BY "{index}""#);
    let table = format!(r#"SELECT {columns} FROM "_storagekit_audit" NOT INDEXED"#);
    let sql = format!(
        "SELECT (SELECT COUNT(*) FROM ({covering} EXCEPT {table})) + (SELECT COUNT(*) FROM ({table} EXCEPT {covering}))"
    );
    conn.query_row(&sql, [], |r| r.get(0)).expect("count the mismatches")
}

fn plan(conn: &Connection, sql: &str) -> Vec<String> {
    let mut stmt = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).expect("prepare the plan");
    stmt.query_map([], |r| r.get::<_, String>(3))
        .expect("query the plan")
        .map(|line| line.expect("plan line"))
        .collect()
}

pub(super) fn covering(conn: &Connection, index: &str, columns: &str) -> bool {
    let sql = format!(r#"SELECT {columns} FROM "_storagekit_audit" INDEXED BY "{index}""#);
    plan(conn, &sql).iter().any(|line| line.contains(&format!("USING COVERING INDEX {index}")))
}

pub(super) fn integrity(conn: &Connection) -> String {
    conn.query_row("PRAGMA integrity_check", [], |r| r.get(0)).expect("integrity_check")
}

pub(super) fn stored(conn: &Connection, event: Uuid) -> (Option<i64>, Option<i64>, Option<i64>, Option<i64>) {
    conn.query_row(
        r#"SELECT "hlc", "physical_time", "logical_count", "node_id" FROM "_storagekit_audit" NOT INDEXED WHERE "event_id" = ?1"#,
        params![event.to_string()],
        |r| {
            Ok((
                r.get::<_, Option<i64>>(0)?,
                r.get::<_, Option<i64>>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, Option<i64>>(3)?,
            ))
        },
    )
    .expect("the stored row")
}

pub(super) fn stored_in(conn: &Connection, table: &str, event: Uuid) -> (Value, Option<i64>, Option<i64>, Option<i64>) {
    conn.query_row(
        &format!(r#"SELECT "hlc", "physical_time", "logical_count", "node_id" FROM "{table}" NOT INDEXED WHERE "event_id" = ?1"#),
        params![event.to_string()],
        |r| {
            Ok((
                r.get::<_, Value>(0)?,
                r.get::<_, Option<i64>>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, Option<i64>>(3)?,
            ))
        },
    )
    .expect("the stored row")
}
