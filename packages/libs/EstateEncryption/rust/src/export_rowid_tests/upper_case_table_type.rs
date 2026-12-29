// codechi:test zut
//! Vector 17: a table whose stored type is upper case fails the export and leaves no copy.

use super::support::{export_refusal, open_source, plaintext_source};
use crate::test_support::Scratch;

/// Vector 17, a table whose stored type is upper case. `PRAGMA writable_schema` rewrites
/// the table's `sqlite_master` type to `TABLE`, which `CREATE TABLE` never writes. The
/// rowid pass's rewrite runs `DELETE FROM encrypted.t` against the copy, which holds no
/// table `t`, so the step fails with SQLite's missing-table text. The failure is at the
/// rowid step, so the export fails and step 9 removes the copy. The source keeps its
/// bytes.
#[test]
fn export_rowid_v17_writable_schema_upper_case_table_type_fails_and_leaves_no_copy() {
    let dir = Scratch::new("v17-upper-type");
    let source = plaintext_source(
        dir.path(),
        "CREATE TABLE t (a, b);
         INSERT INTO t(a, b) VALUES (1, 'x'), (2, 'y'), (3, 'z');
         PRAGMA writable_schema = ON;
         UPDATE sqlite_master SET type = 'TABLE' WHERE name = 't';
         PRAGMA writable_schema = OFF;",
    );
    let stored_type: String = open_source(&source)
        .query_row("SELECT type FROM sqlite_master WHERE name = 't';", [], |r| r.get(0))
        .expect("read the stored table type");
    assert_eq!(stored_type, "TABLE", "fixture: the upper-case type must be in place");
    let before = std::fs::read(&source).expect("read the source fixture");

    let (step, detail) = export_refusal(&source, dir.path());

    assert_eq!((step.as_str(), detail.as_str()), ("rowid", "no such table: encrypted.t"));
    assert_eq!(
        std::fs::read(&source).expect("read the source after the refusal"),
        before,
        "the source keeps its bytes"
    );
}
