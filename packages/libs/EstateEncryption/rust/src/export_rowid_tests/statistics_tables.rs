// codechi:test zut
//! Vectors 10 and 15: `sqlite_stat1` and `sqlite_`-named tables are left to the engine.

use super::support::{export, open_copy, open_source, plaintext_source, select};
use crate::test_support::Scratch;
use crate::*;

/// Vector 10: the source has been ANALYZEd, so `sqlite_stat1` exists. The export
/// must succeed, the table data must come through, and the copy's `sqlite_stat1`
/// must hold the source's rows. The pass must not touch the statistics tables.
#[test]
fn export_rowid_v10_analyzed_source_exports_and_leaves_statistics_alone() {
    let dir = Scratch::new("v10");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE s(v);
         INSERT INTO s(v) VALUES (1), (2), (3), (4);
         CREATE TABLE u(id INTEGER PRIMARY KEY, w);
         INSERT INTO u(id, w) VALUES (1, 'x'), (2, 'y');
         CREATE INDEX s_v ON s(v);
         ANALYZE;",
    );
    let copy = export(&source, dir.path());
    let copy_conn = open_copy(&copy);
    let s_rows = select(&copy_conn, "SELECT v FROM s ORDER BY v;", |r| r.get::<_, i64>(0));
    assert_eq!(s_rows, vec![1, 2, 3, 4], "table s: the copy's values");
    let u_rows = select(&copy_conn, "SELECT id, w FROM u ORDER BY id;", |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    });
    let expected_u: Vec<(i64, String)> = vec![(1, "x".into()), (2, "y".into())];
    assert_eq!(u_rows, expected_u, "table u: the copy's rows");
    let stat_sql = "SELECT tbl, idx, stat FROM sqlite_stat1 ORDER BY tbl, idx;";
    let stat_read = |conn: &Connection| {
        select(conn, stat_sql, |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
    };
    let source_stat = stat_read(&open_source(&source));
    assert!(!source_stat.is_empty(), "fixture: ANALYZE must write sqlite_stat1 rows");
    assert_eq!(stat_read(&copy_conn), source_stat, "sqlite_stat1: the copy's rows");
}

/// Vector 15: the statistics table keeps its own rows. Three tables each have one
/// index, so `ANALYZE` writes one `sqlite_stat1` row per index. Row 2 of that table
/// is deleted. The engine renumbers the copy's `sqlite_stat1` rows from 1, because
/// the table has no index, and the pass never rewrites an `sqlite_` table. So the
/// copy's rows are the source's surviving rows, in rowid order, under rowids 1 and 2.
#[test]
fn export_rowid_v15_statistics_table_gap_is_renumbered_by_the_engine_not_rewritten() {
    let dir = Scratch::new("v15");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE s1(v); CREATE INDEX s1_v ON s1(v);
         CREATE TABLE s2(v); CREATE INDEX s2_v ON s2(v);
         CREATE TABLE s3(v); CREATE INDEX s3_v ON s3(v);
         INSERT INTO s1(v) VALUES (1), (2), (3);
         INSERT INTO s2(v) VALUES (1), (2), (3);
         INSERT INTO s3(v) VALUES (1), (2), (3);
         ANALYZE;
         DELETE FROM sqlite_stat1 WHERE rowid = 2;",
    );
    let copy = export(&source, dir.path());
    let stat_sql = "SELECT rowid, tbl, idx, stat FROM sqlite_stat1 ORDER BY rowid;";
    let read = |conn: &Connection| {
        select(conn, stat_sql, |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, String>(3)?,
            ))
        })
    };
    let source_stat = read(&open_source(&source));
    let copy_stat = read(&open_copy(&copy));
    assert_eq!(source_stat.len(), 2, "fixture: three index rows, one deleted, leave two");
    let copy_rowids: Vec<i64> = copy_stat.iter().map(|(id, _, _, _)| *id).collect();
    assert_eq!(copy_rowids, vec![1, 2], "sqlite_stat1: the copy's rowids, renumbered by the engine");
    let copy_rows: Vec<(String, Option<String>, String)> =
        copy_stat.into_iter().map(|(_, tbl, idx, stat)| (tbl, idx, stat)).collect();
    let source_rows: Vec<(String, Option<String>, String)> =
        source_stat.into_iter().map(|(_, tbl, idx, stat)| (tbl, idx, stat)).collect();
    assert_eq!(copy_rows, source_rows, "sqlite_stat1: the copy's (tbl, idx, stat) rows in rowid order");
}

/// Vector 15, the `sqlite_` prefix. The pass skips a table whose name begins
/// `sqlite_`, in any ASCII case. A name with that prefix is refused for a table
/// created by ordinary `CREATE TABLE`, in upper case or lower, so the prefix check
/// meets only the engine's own tables on that route. This test pins the refusal.
#[test]
fn export_rowid_v15_sqlite_prefix_is_refused_for_user_tables() {
    let dir = Scratch::new("v15-prefix");
    let conn = sqlite_open_v2(dir.path().join("estate.sqlite"), rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("create the source");
    for name in ["SQLITE_x", "sqlite_x"] {
        let refusal = conn
            .execute_batch(&format!("CREATE TABLE {name}(v);"))
            .expect_err("the engine must refuse a user table with the sqlite_ prefix");
        assert!(
            refusal.to_string().contains("reserved for internal use"),
            "CREATE TABLE {name}: the refusal names the reserved prefix, got {refusal}"
        );
    }
}

/// Vector 15, the writable-schema path. `PRAGMA writable_schema` lets a user table
/// take an `sqlite_` name, so the exclusion is reachable from a source the engine
/// refuses on an ordinary connection (the test above). This pins what the export
/// does with such a table: it succeeds and the values come through. The pass skips
/// the table, so `sqlcipher_export`'s numbering stands and the gap closes, and the
/// rowids are renumbered 1, 2 and 3. That renumbering is the residual for this path,
/// flagged for a ruling.
#[test]
fn export_rowid_v15c_writable_schema_sqlite_prefix_reaches_the_exclusion() {
    let dir = Scratch::new("v15c");
    let source = plaintext_source(
        dir.path(),
        "PRAGMA writable_schema = ON;
         CREATE TABLE SQLITE_x(v TEXT);
         INSERT INTO SQLITE_x(v) VALUES ('a'),('b'),('c'),('d');
         DELETE FROM SQLITE_x WHERE rowid = 2;
         PRAGMA writable_schema = OFF;",
    );
    let copy = export(&source, dir.path());
    let query = "SELECT _rowid_, v FROM SQLITE_x ORDER BY _rowid_;";
    let read = |conn: &Connection| {
        select(conn, query, |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
    };
    assert_eq!(
        read(&open_source(&source)),
        vec![(1, "a".to_string()), (3, "c".to_string()), (4, "d".to_string())],
        "premise: the setup leaves rowids 1, 3 and 4"
    );
    assert_eq!(
        read(&open_copy(&copy)),
        vec![(1, "a".to_string()), (2, "c".to_string()), (3, "d".to_string())],
        "the pass skips an sqlite_-named table, so the engine renumbers its rows"
    );
}
