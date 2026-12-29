// codechi:test zut
//! V9: a destination the call created is removed when a later step fails.

use super::support::{
    check_bytes_unchanged, check_entries_unchanged, check_still_plaintext, KEY,
};
use crate::test_support::{entry_names, Scratch};
use crate::*;
use std::path::{Path, PathBuf};

/// A plaintext source whose export fails at its `export` step, after the ATTACH has
/// created the destination. The source's one table has its root page damaged: the
/// page-type byte is set to a value SQLite does not recognise. The schema page and
/// the file header are untouched, so the file still classifies as plaintext and
/// opens. Reading the table is what fails, and `sqlcipher_export` reads it after the
/// ATTACH has created the destination. The damage is made by the test, not by the
/// library, so no seam is needed.
fn source_whose_export_fails(dir: &Path) -> PathBuf {
    let path = dir.join("estate.sqlite");
    let conn = sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap();
    conn.execute_batch(
        "CREATE TABLE t (x TEXT);
         INSERT INTO t VALUES ('a'), ('b'), ('c');",
    )
    .unwrap();
    drop(conn);
    // Page 1 holds the schema, and the first table created takes page 2. The page
    // size is the big-endian u16 at header offset 16.
    let mut bytes = std::fs::read(&path).unwrap();
    let page_size = usize::from(u16::from_be_bytes([bytes[16], bytes[17]]));
    bytes[page_size] = 0xFF;
    std::fs::write(&path, &bytes).unwrap();
    assert_eq!(
        detect_estate_file_state(&path),
        EstateFileState::Plaintext,
        "the source fixture must be a plaintext estate"
    );
    path
}

/// V9. A destination the call created is removed when a later step fails. The
/// failure is the `exportfail` fixture: the ATTACH creates the destination, then the
/// export fails at its `export` step. The step name shows the failure came after the
/// destination was created. The source keeps its bytes, and the directory holds
/// nothing the call left behind.
///
/// The created main file is removed after a failed export, and the directory is left
/// exactly as it was before the call.
#[test]
fn destination_created_by_a_failed_export_is_removed() {
    let scratch = Scratch::new("created-then-fails");
    let source = source_whose_export_fails(scratch.path());
    let dest = scratch.path().join("export.sqlite");
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());

    let result = export_encrypted_copy(&source, &dest, &KEY);

    let mut failures = Vec::new();
    match &result {
        Err(MigrationError::Sqlite { step, .. }) if step == "export" => {}
        other => failures.push(format!(
            "expected a sqlite error at step export (after the ATTACH created the destination), got {other:?}"
        )),
    }
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    // The entries before the call hold only the source. A destination left behind
    // would show here as an extra entry.
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
