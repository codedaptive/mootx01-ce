// codechi:test zut
//! Vectors 11 to 14 and `af2`: sources whose rows break their own forged schema are
//! refused or copied as they stand.

use super::support::{
    export, export_refusal, open_copy, open_source, plaintext_source, select, stored_table_sql,
};
use crate::test_support::Scratch;
use crate::*;

/// Vector 11: `af` holds the TEXT values `'1'`, `'007'` and `'2'`, and its schema is
/// forged to `v INTEGER`, so the rows break their own declared schema. The rewrite
/// would store `'007'` as the integer 7. The copy must not change a stored value, so
/// the export is refused at the rewrite. Rowid 3 is deleted, so the `'007'` row at
/// rowid 2 survives to be compared.
#[test]
fn export_rowid_v11_affinity_forgery_is_refused_not_rewritten() {
    let dir = Scratch::new("v11");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE af(v);
         INSERT INTO af(v) VALUES ('1'), ('007'), ('2');
         DELETE FROM af WHERE rowid = 3;
         PRAGMA writable_schema = ON;
         UPDATE sqlite_master SET sql = 'CREATE TABLE af(v INTEGER)' WHERE name = 'af';
         PRAGMA writable_schema = OFF;",
    );
    assert_eq!(stored_table_sql(&source, "af"), "CREATE TABLE af(v INTEGER)", "fixture: the forgery is in place");
    let (step, detail) = export_refusal(&source, dir.path());
    assert_eq!(step, "rowid", "the refusal's step");
    assert_eq!(detail, r#"the rewritten rows of "af" differ from the source"#, "the refusal's detail");
}

/// Vector 11, quoted name: the table is `ds_"x y`, so the forgery and the rewrite
/// both quote it. The refusal's detail carries the name as `quoted_for_display`
/// writes it, with the inner quote shown as `\"`. That escape is written once, not
/// escaped a second time.
#[test]
fn export_rowid_v11q_affinity_forgery_on_a_quoted_name_is_refused() {
    let dir = Scratch::new("v11q");
    let source = plaintext_source(
        dir.path(),
        r#"CREATE TABLE "ds_""x y"(v);
           INSERT INTO "ds_""x y"(v) VALUES ('1'), ('007'), ('2');
           DELETE FROM "ds_""x y" WHERE rowid = 3;
           PRAGMA writable_schema = ON;
           UPDATE sqlite_master SET sql = 'CREATE TABLE "ds_""x y"(v INTEGER)' WHERE name = 'ds_"x y';
           PRAGMA writable_schema = OFF;"#,
    );
    assert_eq!(
        stored_table_sql(&source, "ds_\"x y"),
        r#"CREATE TABLE "ds_""x y"(v INTEGER)"#,
        "fixture: the forgery is in place"
    );
    let (step, detail) = export_refusal(&source, dir.path());
    assert_eq!(step, "rowid", "the refusal's step");
    assert_eq!(detail, r#"the rewritten rows of "ds_\"x y" differ from the source"#, "the refusal's detail");
}

/// Vector 12: `nni` holds `'a'`, NULL, `'b'` and NULL, and its schema is forged to
/// `NOT NULL ON CONFLICT IGNORE`. The rewrite's INSERT would drop the two NULL rows,
/// so the copy would hold fewer rows than the source. The export must be refused.
#[test]
fn export_rowid_v12_not_null_ignore_forgery_is_refused_not_dropped() {
    let dir = Scratch::new("v12");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE nni(v);
         INSERT INTO nni(v) VALUES ('a'), (NULL), ('b'), (NULL);
         PRAGMA writable_schema = ON;
         UPDATE sqlite_master SET sql = 'CREATE TABLE nni(v NOT NULL ON CONFLICT IGNORE)' WHERE name = 'nni';
         PRAGMA writable_schema = OFF;",
    );
    assert_eq!(
        stored_table_sql(&source, "nni"),
        "CREATE TABLE nni(v NOT NULL ON CONFLICT IGNORE)",
        "fixture: the forgery is in place"
    );
    let (step, detail) = export_refusal(&source, dir.path());
    assert_eq!(step, "rowid", "the refusal's step");
    assert_eq!(detail, r#"the rewritten rows of "nni" differ from the source"#, "the refusal's detail");
}

/// Vector 13: `nnr` holds `'a'`, NULL and `'b'`, and its schema is forged to
/// `NOT NULL ON CONFLICT REPLACE DEFAULT 'forged'`. The rewrite's INSERT would write
/// `'forged'` where the source holds NULL. The row count is the same, so only the
/// value comparison can catch this, and the export must be refused.
#[test]
fn export_rowid_v13_not_null_replace_forgery_is_refused_not_replaced() {
    let dir = Scratch::new("v13");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE nnr(v);
         INSERT INTO nnr(v) VALUES ('a'), (NULL), ('b');
         PRAGMA writable_schema = ON;
         UPDATE sqlite_master SET sql = 'CREATE TABLE nnr(v NOT NULL ON CONFLICT REPLACE DEFAULT ''forged'')' WHERE name = 'nnr';
         PRAGMA writable_schema = OFF;",
    );
    assert_eq!(
        stored_table_sql(&source, "nnr"),
        "CREATE TABLE nnr(v NOT NULL ON CONFLICT REPLACE DEFAULT 'forged')",
        "fixture: the forgery is in place"
    );
    let (step, detail) = export_refusal(&source, dir.path());
    assert_eq!(step, "rowid", "the refusal's step");
    assert_eq!(detail, r#"the rewritten rows of "nnr" differ from the source"#, "the refusal's detail");
}

/// Vector 14: `ck` has a CHECK that its own rows break, because the source was built
/// with `ignore_check_constraints` on. Rowid 2 (the `-2`) is deleted, and the `-4`
/// at rowid 4 still breaks the CHECK. The export must copy these rows as they stand:
/// the rewrite has to run with CHECK ignored, as `sqlcipher_export` does, or the
/// `-4` is refused.
#[test]
fn export_rowid_v14_check_violation_in_the_source_is_copied_as_it_stands() {
    let dir = Scratch::new("v14");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE ck(v INTEGER CHECK(v > 0));
         PRAGMA ignore_check_constraints = ON;
         INSERT INTO ck(v) VALUES (1), (-2), (3), (-4);
         DELETE FROM ck WHERE rowid = 2;",
    );
    let copy = export(&source, dir.path());
    let rows = select(&open_copy(&copy), "SELECT _rowid_, v FROM ck ORDER BY _rowid_;", |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
    });
    let rowids: Vec<i64> = rows.iter().map(|(id, _)| *id).collect();
    let values: Vec<i64> = rows.iter().map(|(_, v)| *v).collect();
    assert_eq!(rowids, vec![1, 3, 4], "table ck: the copy's _rowid_ values");
    assert_eq!(values, vec![1, 3, -4], "table ck: the copy's values, the CHECK-breaking -4 included");
}

/// Vector 11, indexed control: the forgery of vector 11 on a table that has an
/// index. An indexed table is not rewritten, so the engine's raw copy stands. The
/// copy keeps the source's rowids and the stored values, including the TEXT `'007'`.
#[test]
fn export_rowid_af2_indexed_forgery_is_copied_as_it_stands() {
    let dir = Scratch::new("af2");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE af2(v);
         CREATE INDEX af2_v ON af2(v);
         INSERT INTO af2(v) VALUES ('1'), ('007'), ('2');
         DELETE FROM af2 WHERE rowid = 3;
         PRAGMA writable_schema = ON;
         UPDATE sqlite_master SET sql = 'CREATE TABLE af2(v INTEGER)' WHERE name = 'af2';
         PRAGMA writable_schema = OFF;",
    );
    assert_eq!(stored_table_sql(&source, "af2"), "CREATE TABLE af2(v INTEGER)", "fixture: the forgery is in place");
    let copy = export(&source, dir.path());
    let read = |conn: &Connection| {
        select(conn, "SELECT rowid, quote(v) FROM af2 ORDER BY rowid;", |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })
    };
    let source_rows = read(&open_source(&source));
    assert_eq!(source_rows.len(), 2, "fixture: one delete leaves two rows");
    assert_eq!(read(&open_copy(&copy)), source_rows, "table af2: the copy's rowids and stored values");
}
