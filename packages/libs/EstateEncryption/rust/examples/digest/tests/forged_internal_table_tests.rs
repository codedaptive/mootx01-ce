use super::*;

#[test]
fn forged_sqlite_stat4_with_a_payload_column_makes_the_digest_fail() {
    assert_forged_internal_table_fails("stat4pay", "sqlite_stat4", "payload", "payload");
}

#[test]
fn forged_sqlite_sequence_with_an_extra_column_makes_the_digest_fail() {
    // The secret rides in the third column, which the sequence digest does not
    // read.
    assert_forged_internal_table_fails("seqsecret", "sqlite_sequence", "name,seq,secret", "secret");
}

#[test]
fn forged_sqlite_stat1_with_an_extra_column_makes_the_digest_fail() {
    assert_forged_internal_table_fails("stat1secret", "sqlite_stat1", "tbl,idx,stat,secret", "secret");
}

#[test]
fn internal_table_with_the_canonical_sql_but_a_foreign_tbl_name_fails() {
    // tbl_name is a TEXT column of its own, and a skipped row folds nothing, so
    // an internal table is skipped only when tbl_name repeats its name.
    let conn = forged_row_db("table", "sqlite_stat1", Some("CREATE TABLE sqlite_stat1(tbl,idx,stat)"));
    conn.execute_batch(
        "PRAGMA writable_schema=ON; \
         UPDATE sqlite_master SET tbl_name='hidden secret' WHERE name='sqlite_stat1'; \
         PRAGMA writable_schema=OFF;",
    )
    .expect("forge tbl_name");
    let err = estate_digest(&conn).expect_err("a foreign tbl_name must fail the digest");
    assert!(err.to_string().contains("sqlite_stat1"), "{err}");
}

#[test]
fn the_internal_tables_sqlite_really_creates_digest_and_have_the_canonical_sql() {
    // Created by SQLite itself (AUTOINCREMENT, then ANALYZE over an index), not
    // forged: the sql below is read back from sqlite_master and is the text the
    // allow-list compares against. The vendored build (packages/libs/SQLCipher/rust)
    // does not define SQLITE_ENABLE_STAT4, so openStatTable in sqlite3.c lists
    // sqlite_stat4 with no columns and ANALYZE creates sqlite_stat1 only.
    let conn = autoincrement_db();
    conn.execute_batch("CREATE INDEX ai ON a(v); ANALYZE;")
        .expect("create index and analyze");
    let sql_of = |name: &str| -> String {
        conn.query_row(
            "SELECT sql FROM sqlite_master WHERE type='table' AND name=?1 AND tbl_name=?1;",
            params![name],
            |r| r.get(0),
        )
        .unwrap_or_else(|e| panic!("{name} must exist with tbl_name = name: {e}"))
    };
    assert_eq!(sql_of("sqlite_sequence"), "CREATE TABLE sqlite_sequence(name,seq)");
    assert_eq!(sql_of("sqlite_stat1"), "CREATE TABLE sqlite_stat1(tbl,idx,stat)");
    let stat4: i64 = conn
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE name = 'sqlite_stat4';",
            [],
            |r| r.get(0),
        )
        .expect("count sqlite_stat4");
    assert_eq!(
        stat4, 0,
        "the vendored build does not define SQLITE_ENABLE_STAT4, so ANALYZE must not create sqlite_stat4"
    );
    let digest = estate_digest(&conn).expect("real internal tables must digest");
    assert_eq!(digest.schema.0, 2, "table a and index ai; the internal tables are skipped");
    assert_eq!(listed_names(&conn), vec!["a".to_string()]);
}

#[test]
fn a_canonical_sqlite_stat4_table_written_by_an_engine_with_stat4_is_skipped_by_the_digest() {
    // A populated estate written by an engine built with SQLITE_ENABLE_STAT4 (the
    // rusqlite bundled SQLCipher 4.5.3 the Rust port linked before the vendored
    // engine) holds a real sqlite_stat4 table after ANALYZE. The vendored engine
    // never creates one, so the file is built here with `writable_schema`, the
    // way the forged-table tests build theirs: a table `h` with the stat4 columns
    // is renamed to sqlite_stat4 with the canonical sql. The allow-list must
    // still skip it, whatever its rows hold, so the digest equals that of the
    // same file with no stat4 table. This passes on an engine with STAT4 and on
    // the vendored one: the allow-list reads sqlite_master, not the engine build.
    let setup = "CREATE TABLE a(x); INSERT INTO a VALUES (1); INSERT INTO a VALUES (2);";
    let without = {
        let (conn, _db) = forged_file("stat4none", setup, "");
        estate_digest(&conn).expect("the file without sqlite_stat4 must digest")
    };
    assert_eq!(without.schema.0, 1, "fixture precondition: only table a is folded");

    let forge = "UPDATE sqlite_master SET name='sqlite_stat4', tbl_name='sqlite_stat4', \
                 sql='CREATE TABLE sqlite_stat4(tbl,idx,neq,nlt,ndlt,sample)' WHERE name='h';";
    // Two different row contents: the digest must not fold either of them.
    let rows = [
        ("stat4a", "'a','old_ix','2 1','0 0','0 0',x'0102'"),
        ("stat4b", "'zz','other_ix','9','9','9',x'ff'"),
    ];
    for (tag, row) in rows {
        let with_stat4 = format!(
            "{setup} CREATE TABLE h(tbl,idx,neq,nlt,ndlt,sample); INSERT INTO h VALUES ({row});"
        );
        let (conn, _db) = forged_file(tag, &with_stat4, forge);
        let stored: i64 = conn
            .query_row("SELECT count(*) FROM sqlite_stat4;", [], |r| r.get(0))
            .expect("SQLite must load the stat4 table");
        assert_eq!(stored, 1, "fixture precondition: the stat4 row is readable ({tag})");
        let digest = estate_digest(&conn).unwrap_or_else(|e| {
            panic!("a canonical sqlite_stat4 table is internal and must digest ({tag}): {e}")
        });
        assert_eq!(digest, without, "{tag}: sqlite_stat4 is skipped, so the digest is unchanged");
    }
}
