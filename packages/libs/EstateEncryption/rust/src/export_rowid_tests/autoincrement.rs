// codechi:test zut
//! Vector D: an AUTOINCREMENT table keeps its ids and its `sqlite_sequence` row.

use super::support::{export, open_copy, open_source, plaintext_source, select};
use crate::test_support::Scratch;
use crate::*;

/// Vector D: an AUTOINCREMENT table. Its `sqlite_sequence` row keeps the highest id
/// ever issued, so deleting the highest id leaves the sequence at 4. The ids are the
/// rowids, so the engine copies them. The copy must keep both the ids and the
/// sequence row.
#[test]
fn export_rowid_d_autoincrement_ids_and_sequence_are_kept() {
    let dir = Scratch::new("vD");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE ai(id INTEGER PRIMARY KEY AUTOINCREMENT, v);
         INSERT INTO ai(v) VALUES ('a'), ('b'), ('c'), ('d');
         DELETE FROM ai WHERE id = 4;",
    );
    let copy = export(&source, dir.path());
    let ids_sql = "SELECT _rowid_, v FROM ai ORDER BY _rowid_;";
    let read_ids = |conn: &Connection| {
        select(conn, ids_sql, |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
    };
    let seq_sql = "SELECT name, seq FROM sqlite_sequence WHERE name = 'ai';";
    let read_seq = |conn: &Connection| {
        select(conn, seq_sql, |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
    };
    let source_conn = open_source(&source);
    let source_ids = read_ids(&source_conn);
    let source_seq = read_seq(&source_conn);
    let copy_conn = open_copy(&copy);
    assert_eq!(source_ids.len(), 3, "fixture: four inserts and one delete leave three rows");
    assert_eq!(read_ids(&copy_conn), source_ids, "table ai: the copy's ids and values");
    assert_eq!(source_seq, vec![("ai".to_string(), 4)], "fixture: the sequence keeps the deleted high id");
    assert_eq!(read_seq(&copy_conn), source_seq, "sqlite_sequence: the copy's row for ai");
}
