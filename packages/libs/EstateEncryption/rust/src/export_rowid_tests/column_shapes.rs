// codechi:test zut
//! Vectors 7 to 9: a column named `rowid`, a VIRTUAL generated column, and every rowid
//! alias taken as a column name.

use super::support::{export, open_copy, open_source, plaintext_source, select};
use crate::test_support::Scratch;
use crate::*;

/// Vector 7: the table has a TEXT column named `rowid`, so `rowid` is not a free
/// alias and the copy's rowids must be kept under `_rowid_`. The column values must
/// survive too.
#[test]
fn export_rowid_v07_column_named_rowid_keeps_the_source_rowids() {
    let dir = Scratch::new("v07");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE shadow(rowid TEXT, v);
         INSERT INTO shadow(rowid, v) VALUES ('x', 'a'), ('y', 'b'), ('z', 'c');
         DELETE FROM shadow WHERE _rowid_ = 2;",
    );
    let copy = export(&source, dir.path());
    let rows = select(
        &open_copy(&copy),
        "SELECT _rowid_, rowid, v FROM shadow ORDER BY _rowid_;",
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
    );
    let rowids: Vec<i64> = rows.iter().map(|(id, _, _)| *id).collect();
    let column: Vec<String> = rows.iter().map(|(_, text, _)| text.clone()).collect();
    assert_eq!(rowids, vec![1, 3], "table shadow: the copy's _rowid_ values");
    assert_eq!(column, vec!["x".to_string(), "z".to_string()], "table shadow: the column named rowid");
}

/// Vector 8: `b` is a VIRTUAL generated column, so the copy stores only `a` and
/// recomputes `b`. The copy's rowids must match the source's, and `b` must be
/// recomputed from them.
#[test]
fn export_rowid_v08_virtual_generated_column_keeps_the_source_rowids() {
    let dir = Scratch::new("v08");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE gen(a, b AS (a * 2) VIRTUAL);
         INSERT INTO gen(a) VALUES (1), (2), (3);
         DELETE FROM gen WHERE rowid = 2;",
    );
    let copy = export(&source, dir.path());
    let rows = select(&open_copy(&copy), "SELECT _rowid_, a, b FROM gen ORDER BY _rowid_;", |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))
    });
    let rowids: Vec<i64> = rows.iter().map(|(id, _, _)| *id).collect();
    let b: Vec<i64> = rows.iter().map(|(_, _, b)| *b).collect();
    assert_eq!(rowids, vec![1, 3], "table gen: the copy's _rowid_ values");
    assert_eq!(b, vec![2, 6], "table gen: the generated column b, recomputed from a");
}

/// Vector 9: `rowid`, `_rowid_` and `oid` are all column names, so no alias reaches
/// the real rowid and the contract leaves those rowids unasserted. This test checks
/// that the export succeeds and that the surviving rows and their column values are
/// equal to the source's.
#[test]
fn export_rowid_v09_every_rowid_alias_taken_export_still_copies_the_rows() {
    let dir = Scratch::new("v09");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE allshadow(rowid, _rowid_, oid, v);
         INSERT INTO allshadow(rowid, _rowid_, oid, v)
             VALUES ('r1', 's1', 'o1', 'a'), ('r2', 's2', 'o2', 'b'), ('r3', 's3', 'o3', 'c');
         DELETE FROM allshadow WHERE v = 'b';",
    );
    let copy = export(&source, dir.path());
    let sql = "SELECT rowid, _rowid_, oid, v FROM allshadow ORDER BY v;";
    let read = |conn: &Connection| {
        select(conn, sql, |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })
    };
    let source_rows = read(&open_source(&source));
    let copy_rows = read(&open_copy(&copy));
    assert_eq!(source_rows.len(), 2, "fixture: one delete leaves two rows");
    assert_eq!(copy_rows.len(), 2, "table allshadow: the copy's row count");
    assert_eq!(copy_rows, source_rows, "table allshadow: the copy's rows and values");
}
