use rusqlite::types::Value;
use rusqlite::{params, Connection};

use super::legacy_support::{
    HLC_DDL, HLC_INDEX, ROW_HLC_DDL, ROW_HLC_INDEX, audit_index_names, table_exists,
};
use super::probe_support::index_entries;
use super::reserve12_support::{
    RESERVE12_EVENT_1, RESERVE12_EVENT_2, RESERVE12_LEGACY_COLUMNS, RESERVE12_PACKED_1,
    RESERVE12_PACKED_2, RESERVE12_ROW_1, RESERVE12_ROW_2, reserve12_expected, reserve12_row,
    reserve12_rowid, reserve12_tuple,
};
use super::support::{CHRONO, CHRONO_DDL, ROW_CHRONO, ROW_CHRONO_DDL};

fn sorted_audit_columns(conn: &Connection) -> Vec<String> {
    let mut stmt = conn
        .prepare(r#"SELECT "name" FROM pragma_table_info('_storagekit_audit') ORDER BY "name""#)
        .expect("prepare the column list");
    stmt.query_map([], |r| r.get::<_, String>(0))
        .expect("query the column list")
        .map(|name| name.expect("column name"))
        .collect()
}

fn reason_nullable(conn: &Connection) -> bool {
    let not_null: i64 = conn
        .query_row(
            r#"SELECT "notnull" FROM pragma_table_info('_storagekit_audit') WHERE "name" = 'reason'"#,
            [],
            |r| r.get(0),
        )
        .expect("the reason column");
    not_null == 0
}

fn index_sql(conn: &Connection, index: &str) -> String {
    conn.query_row(
        r#"SELECT "sql" FROM sqlite_master WHERE "type" = 'index' AND "name" = ?1"#,
        params![index],
        |r| r.get(0),
    )
    .expect("the stored index DDL")
}

fn index_key_columns(conn: &Connection, index: &str) -> Vec<String> {
    let mut stmt = conn
        .prepare(r#"SELECT "name" FROM pragma_index_info(?1) ORDER BY "seqno""#)
        .expect("prepare the index key list");
    stmt.query_map(params![index], |r| r.get::<_, String>(0))
        .expect("query the index key list")
        .map(|name| name.expect("key column name"))
        .collect()
}

pub(super) fn assert_reserve12_historical(conn: &Connection) {
    assert_eq!(sorted_audit_columns(conn), RESERVE12_LEGACY_COLUMNS, "the three split columns are absent");
    assert!(reason_nullable(conn), "reason is nullable");
    assert!(!table_exists(conn, "_storagekit_migrations"), "the fixture carries no migration ledger");
    assert_eq!(index_sql(conn, HLC_INDEX), HLC_DDL, "the packed hlc index keeps its stored DDL");
    assert_eq!(index_sql(conn, ROW_HLC_INDEX), ROW_HLC_DDL, "the packed row index keeps its stored DDL");
    assert_eq!(index_sql(conn, CHRONO), CHRONO_DDL, "the chronological index keeps its stored DDL");
    assert_eq!(index_sql(conn, ROW_CHRONO), ROW_CHRONO_DDL, "the row chronological index keeps its stored DDL");
    assert_eq!(
        reserve12_row(conn, RESERVE12_EVENT_1),
        reserve12_expected(RESERVE12_ROW_1, RESERVE12_PACKED_1),
        "row 1 as the historical estate holds it"
    );
    assert_eq!(
        reserve12_row(conn, RESERVE12_EVENT_2),
        reserve12_expected(RESERVE12_ROW_2, RESERVE12_PACKED_2),
        "row 2 as the historical estate holds it"
    );
}

pub(super) fn assert_reserve12_restored(conn: &Connection) {
    let mut columns = RESERVE12_LEGACY_COLUMNS.to_vec();
    columns.extend(["logical_count", "node_id", "physical_time"]);
    columns.sort();
    assert_eq!(sorted_audit_columns(conn), columns, "the three split columns are added");
    assert!(!table_exists(conn, "_storagekit_migrations"), "the repair creates no migration ledger");

    assert_eq!(
        reserve12_tuple(conn, RESERVE12_EVENT_1),
        (Value::Integer(RESERVE12_PACKED_1), Some(1_000_000_000_000), Some(3), Some(7)),
        "row 1 restores its whole tuple"
    );
    assert_eq!(
        reserve12_tuple(conn, RESERVE12_EVENT_2),
        (Value::Integer(RESERVE12_PACKED_2), Some(42), Some(1), Some(2)),
        "row 2 restores its whole tuple"
    );
    assert_eq!(
        reserve12_row(conn, RESERVE12_EVENT_1),
        reserve12_expected(RESERVE12_ROW_1, RESERVE12_PACKED_1),
        "row 1 content is unchanged"
    );
    assert_eq!(
        reserve12_row(conn, RESERVE12_EVENT_2),
        reserve12_expected(RESERVE12_ROW_2, RESERVE12_PACKED_2),
        "row 2 content is unchanged"
    );

    let (row1, row2) = (reserve12_rowid(conn, RESERVE12_EVENT_1), reserve12_rowid(conn, RESERVE12_EVENT_2));
    assert_eq!(index_key_columns(conn, CHRONO), ["physical_time", "logical_count", "node_id"], "the chrono key");
    assert_eq!(
        index_key_columns(conn, ROW_CHRONO),
        ["row_id", "physical_time", "logical_count", "node_id"],
        "the row chrono key"
    );
    assert_eq!(
        index_entries(conn, CHRONO),
        vec![
            (row2, Value::Integer(42), Value::Integer(1), Value::Integer(2)),
            (row1, Value::Integer(1_000_000_000_000), Value::Integer(3), Value::Integer(7)),
        ],
        "the chrono index holds exactly its entries in time order"
    );
    assert_eq!(
        index_entries(conn, ROW_CHRONO),
        vec![
            (row1, Value::Integer(1_000_000_000_000), Value::Integer(3), Value::Integer(7)),
            (row2, Value::Integer(42), Value::Integer(1), Value::Integer(2)),
        ],
        "the row chrono index holds exactly its entries in row order"
    );

    let names: Vec<String> = audit_index_names(conn).into_iter().filter(|n| !n.starts_with("sqlite_autoindex")).collect();
    assert_eq!(names, [CHRONO, ROW_CHRONO], "the packed-column indexes are dropped");
}
