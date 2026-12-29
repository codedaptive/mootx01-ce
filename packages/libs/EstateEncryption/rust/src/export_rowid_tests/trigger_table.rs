// codechi:test zut
//! Vector 6: a keyless table with triggers keeps its rowids, its trigger log is copied
//! exactly, and the trigger tripwire can report a difference.

use super::support::{export, open_copy, open_source, plaintext_source, select, KEY};
use crate::test_support::Scratch;
use crate::*;
use std::path::{Path, PathBuf};

/// The source for vector 6: a keyless table `trg` with AFTER INSERT and AFTER DELETE
/// triggers that log into `trglog`, four inserts, then rowid 2 deleted.
fn trigger_source(dir: &Path) -> PathBuf {
    plaintext_source(
        dir,
        "CREATE TABLE trg(v);
         CREATE TABLE trglog(id INTEGER PRIMARY KEY, note);
         CREATE TRIGGER trg_ins AFTER INSERT ON trg BEGIN
             INSERT INTO trglog(note) VALUES ('ins:' || NEW.v);
         END;
         CREATE TRIGGER trg_del AFTER DELETE ON trg BEGIN
             INSERT INTO trglog(note) VALUES ('del:' || OLD.v);
         END;
         INSERT INTO trg(v) VALUES ('a'), ('b'), ('c'), ('d');
         DELETE FROM trg WHERE rowid = 2;",
    )
}

/// Vector 6, the `trg` half: the keyless table with triggers keeps the source's
/// rowids in the copy.
#[test]
fn export_rowid_v06_trigger_table_keeps_the_source_rowids() {
    let dir = Scratch::new("v06-trg");
    let source = trigger_source(dir.path());
    let copy = export(&source, dir.path());
    let rows = select(&open_copy(&copy), "SELECT _rowid_, v FROM trg ORDER BY _rowid_;", |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    });
    let expected: Vec<(i64, String)> = vec![(1, "a".into()), (3, "c".into()), (4, "d".into())];
    assert_eq!(rows, expected, "table trg: the copy's rowids and values");
}

/// The `trglog` rows of an open connection, `(id, note)`, in id order.
fn trglog_rows(conn: &Connection) -> Vec<(i64, String)> {
    select(conn, "SELECT id, note FROM trglog ORDER BY id;", |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    })
}

/// The trigger tripwire's comparison, shared by the normal test and the
/// broken-precondition test. The copy's `trglog` must equal the source's, row for
/// row. Returns `None` when they are equal, and the source's and the copy's rows
/// when they differ.
fn trglog_difference(source: &Path, copy: &Path) -> Option<(Vec<(i64, String)>, Vec<(i64, String)>)> {
    let source_log = trglog_rows(&open_source(source));
    let copy_log = trglog_rows(&open_copy(copy));
    (source_log != copy_log).then_some((source_log, copy_log))
}

/// Vector 6, the `trglog` half: the copy's triggers must not write log rows while the
/// export writes `trg`, so the copy's log equals the source's exactly (five rows).
#[test]
fn export_rowid_v06_trigger_log_is_copied_exactly() {
    let dir = Scratch::new("v06-log");
    let source = trigger_source(dir.path());
    let copy = export(&source, dir.path());
    assert_eq!(
        trglog_rows(&open_source(&source)).len(),
        5,
        "fixture: four inserts and one delete log five rows"
    );
    assert_eq!(
        trglog_difference(&source, &copy),
        None,
        "table trglog: the copy's log must equal the source's exactly"
    );
}

/// Vector 6, the tripwire's broken-precondition case. The pass is correct only while
/// the copy's triggers stay unloaded on the connection that writes `trg`. This test
/// loads them: a fresh connection, with the source as `main`, attaches the copy,
/// which loads its schema, and runs the pass's rewrite of `trg`. The copy's triggers
/// fire and its log gains rows, so the tripwire's comparison must report a
/// difference. If it reported none, the tripwire could not see a broken precondition.
#[test]
fn export_rowid_v06_tripwire_reports_a_difference_when_the_copy_triggers_fire() {
    let dir = Scratch::new("v06-broken");
    let source = trigger_source(dir.path());
    let copy = export(&source, dir.path());
    {
        let conn = open_source(&source);
        let key_literal = raw_key_literal(&key_hex(&KEY)).expect("the test key is 32 bytes");
        let attach = format!(
            "ATTACH {} AS encrypted KEY {key_literal};",
            sql_quoted(copy.to_str().expect("the scratch path is UTF-8")),
        );
        conn.execute_batch(&attach).expect("attach the copy with the key");
        conn.execute_batch(
            "DELETE FROM encrypted.trg; \
             INSERT INTO encrypted.trg(rowid, v) SELECT rowid, v FROM main.trg ORDER BY rowid;",
        )
        .expect("the pass's rewrite of trg");
    }
    let (source_log, copy_log) = trglog_difference(&source, &copy)
        .expect("the copy's log must change once its triggers load, so the tripwire reports a difference");
    assert!(
        copy_log.len() > source_log.len(),
        "the copy's log must gain rows: source {source_log:?}, copy {copy_log:?}"
    );
}
