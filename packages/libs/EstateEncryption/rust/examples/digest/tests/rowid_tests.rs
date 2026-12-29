use super::*;

#[test]
fn shadowed_rowid_column_folds_the_real_rowid_through_underscore_rowid() {
    let plain = shadowed_rowid_db(false);
    let padded = shadowed_rowid_db(true);
    let (rows_a, a) = table_digest(&plain, "r").expect("table digest");
    let (rows_b, b) = table_digest(&padded, "r").expect("table digest");
    assert_eq!((rows_a, rows_b), (1, 1), "one surviving row in each copy");
    assert_ne!(
        a, b,
        "rowids 1 and 2 hold the same column values; _rowid_ must fold the real rowid"
    );
}

#[test]
fn three_shadowed_rowid_aliases_make_the_digest_fail() {
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open in-memory database");
    conn.execute_batch(
        "CREATE TABLE s(rowid, _rowid_, oid, v); \
         INSERT INTO s(v) VALUES ('x');",
    )
    .expect("create s");
    assert!(
        table_digest(&conn, "s").is_err(),
        "rowid, _rowid_ and oid are all column names: the digest must fail, not skip the rowid"
    );
    assert!(
        estate_digest(&conn).is_err(),
        "the estate digest must fail when a table has no usable rowid alias"
    );
}

#[test]
fn rowid_alias_names_match_column_names_ascii_case_insensitively() {
    for create in ["CREATE TABLE r(ROWID, v);", "CREATE TABLE r(RoWiD, _RowId_, v);"] {
        let build = |pad: bool| {
            let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
                .expect("SQLite initialization succeeds")
                .expect("open in-memory database");
            conn.execute(create, []).expect("create r");
            if pad {
                conn.execute("INSERT INTO r(v) VALUES ('pad');", [])
                    .expect("insert pad row");
            }
            conn.execute("INSERT INTO r(v) VALUES ('x');", [])
                .expect("insert x row");
            if pad {
                conn.execute("DELETE FROM r WHERE v = 'pad';", [])
                    .expect("delete pad row");
            }
            conn
        };
        let (_, a) = table_digest(&build(false), "r").expect("table digest");
        let (_, b) = table_digest(&build(true), "r").expect("table digest");
        assert_ne!(a, b, "{create}: the real rowid (1 against 2) must be folded");
    }
}
