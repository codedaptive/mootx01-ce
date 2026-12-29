use super::*;

#[test]
fn is_reserved_name_is_the_sqlite_prefix_compared_ascii_case_insensitively() {
    for name in ["sqlite_sequence", "sqlite_stat1", "SQLITE_SEQUENCE", "SqLiTe_x", "sqlite_"] {
        assert!(is_reserved_name(name), "{name} must be reserved");
    }
    for name in ["sqlite1", "SQLiteCache", "sqlite", "xsqlite_a", ""] {
        assert!(!is_reserved_name(name), "{name} must not be reserved");
    }
}

#[test]
fn user_tables_named_sqlite1_and_sqlite_cache_are_listed() {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute_batch("CREATE TABLE sqlite1(x); CREATE TABLE SQLiteCache(x);")
        .expect("create user tables");
    assert_eq!(
        listed_names(&conn),
        vec!["SQLiteCache".to_string(), "sqlite1".to_string()],
        "listed in BINARY name order"
    );
}

#[test]
fn content_change_in_user_table_named_sqlite1_or_sqlite_cache_changes_total() {
    for name in ["sqlite1", "SQLiteCache"] {
        let before = estate_digest(&named_table_db(name, 1))
            .expect("estate digest")
            .total;
        let after = estate_digest(&named_table_db(name, 2))
            .expect("estate digest")
            .total;
        assert_ne!(before, after, "a content change in user table {name} must change TOTAL");
    }
}

#[test]
fn sqlite_sequence_and_sqlite_stat1_are_not_listed_as_tables() {
    let conn = autoincrement_db();
    conn.execute_batch("CREATE INDEX ai ON a(v); ANALYZE;")
        .expect("create index and analyze");
    let stat1: i64 = conn
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE name = 'sqlite_stat1';",
            [],
            |r| r.get(0),
        )
        .expect("count sqlite_stat1");
    assert_eq!(stat1, 1, "fixture precondition: ANALYZE must create sqlite_stat1");
    assert_eq!(
        listed_names(&conn),
        vec!["a".to_string()],
        "sqlite_sequence and sqlite_stat1 are reserved, so only table a is listed"
    );
}
