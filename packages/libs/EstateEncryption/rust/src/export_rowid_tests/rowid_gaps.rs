// codechi:test zut
//! Vectors 1 to 5: a gap left by a `DELETE` keeps its rowids in a keyless table, an
//! INTEGER PRIMARY KEY table, an indexed table, a WITHOUT ROWID table and a quoted name.

use super::support::{export, open_copy, plaintext_source, select};
use crate::test_support::Scratch;

/// Vector 1: a keyless table with no index. Rowid 2 is deleted, so the copy must
/// keep rowids 1, 3 and 4 rather than renumber the survivors to 1, 2 and 3.
#[test]
fn export_rowid_v01_keyless_gap_keeps_the_source_rowids() {
    let dir = Scratch::new("v01");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE r(v);
         INSERT INTO r(v) VALUES ('a'), ('b'), ('c'), ('d');
         DELETE FROM r WHERE rowid = 2;",
    );
    let copy = export(&source, dir.path());
    let rows = select(&open_copy(&copy), "SELECT _rowid_, v FROM r ORDER BY _rowid_;", |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    });
    let expected: Vec<(i64, String)> = vec![(1, "a".into()), (3, "c".into()), (4, "d".into())];
    assert_eq!(rows, expected, "table r: the copy's rowids and values");
}

/// Vector 2, a control. The INTEGER PRIMARY KEY is the rowid, and the engine's copy
/// keeps its values, so the gap survives.
#[test]
fn export_rowid_v02_integer_primary_key_gap_is_kept() {
    let dir = Scratch::new("v02");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE ipk(id INTEGER PRIMARY KEY, v);
         INSERT INTO ipk(id, v) VALUES (1, 'a'), (2, 'b'), (3, 'c'), (4, 'd');
         DELETE FROM ipk WHERE id = 2;",
    );
    let copy = export(&source, dir.path());
    let rows = select(&open_copy(&copy), "SELECT _rowid_, v FROM ipk ORDER BY _rowid_;", |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    });
    let expected: Vec<(i64, String)> = vec![(1, "a".into()), (3, "c".into()), (4, "d".into())];
    assert_eq!(rows, expected, "table ipk: the copy's rowids and values");
}

/// Vector 3, a control. The table has an index, and the engine's copy keeps its
/// rowids, so the gap survives.
#[test]
fn export_rowid_v03_indexed_table_gap_is_kept() {
    let dir = Scratch::new("v03");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE idx(v);
         CREATE INDEX idx_v ON idx(v);
         INSERT INTO idx(v) VALUES ('a'), ('b'), ('c'), ('d');
         DELETE FROM idx WHERE rowid = 2;",
    );
    let copy = export(&source, dir.path());
    let rows = select(&open_copy(&copy), "SELECT _rowid_, v FROM idx ORDER BY _rowid_;", |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    });
    let expected: Vec<(i64, String)> = vec![(1, "a".into()), (3, "c".into()), (4, "d".into())];
    assert_eq!(rows, expected, "table idx: the copy's rowids and values");
}

/// Vector 4, a control. A WITHOUT ROWID table has no rowid to keep. Its rows, keyed
/// by the primary key, must come through unchanged.
#[test]
fn export_rowid_v04_without_rowid_rows_are_unchanged() {
    let dir = Scratch::new("v04");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE wr(k PRIMARY KEY, v) WITHOUT ROWID;
         INSERT INTO wr(k, v) VALUES ('a', 1), ('b', 2), ('c', 3);",
    );
    let copy = export(&source, dir.path());
    let rows = select(&open_copy(&copy), "SELECT k, v FROM wr ORDER BY k;", |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
    });
    let expected: Vec<(String, i64)> = vec![("a".into(), 1), ("b".into(), 2), ("c".into(), 3)];
    assert_eq!(rows, expected, "table wr: the copy's rows");
}

/// Vector 5: the table name is `ds_"x y`, with a double quote and a space, so every
/// SQL use of it must quote the name and double the quote. The table is keyless
/// with no index, which is the case the rowid pass covers.
#[test]
fn export_rowid_v05_quoted_table_name_keeps_the_source_rowids() {
    let dir = Scratch::new("v05");
    let source = plaintext_source(
        dir.path(),
        r#"CREATE TABLE "ds_""x y"(v);
           INSERT INTO "ds_""x y"(v) VALUES ('a'), ('b'), ('c'), ('d');
           DELETE FROM "ds_""x y" WHERE rowid = 2;"#,
    );
    let copy = export(&source, dir.path());
    let rows = select(
        &open_copy(&copy),
        r#"SELECT _rowid_, v FROM "ds_""x y" ORDER BY _rowid_;"#,
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
    );
    let expected: Vec<(i64, String)> = vec![(1, "a".into()), (3, "c".into()), (4, "d".into())];
    assert_eq!(rows, expected, "table ds_\"x y: the copy's rowids and values");
}
