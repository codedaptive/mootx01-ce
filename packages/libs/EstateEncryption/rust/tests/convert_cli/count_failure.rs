// codechi:test zut
//! A count that fails after a successful export exits 1 and removes the destination.

use std::path::{Path, PathBuf};

use estate_encryption::{
    detect_estate_file_state, export_encrypted_copy, verification_counts, EstateFileState,
};

use super::support::{
    decode_hex, expect_no_breaches, export_refusal_breaches, run_convert, Scratch,
};

/// Writes a plaintext estate at `dir/source.sqlite` holding `drawers`, `kg_facts`
/// and `tunnels`, with `rows` giving their row counts in that order. It has no
/// `recall_trace` table, so the export copies the three tables, and the count of
/// `recall_trace` is the read that fails after the export has succeeded.
fn plaintext_source_without_recall_trace(dir: &Path, rows: [usize; 3]) -> PathBuf {
    let path = dir.join("source.sqlite");
    let conn = estate_encryption::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open the source fixture");
    conn.execute_batch(
        "CREATE TABLE drawers (id TEXT PRIMARY KEY);
         CREATE TABLE kg_facts (id TEXT PRIMARY KEY);
         CREATE TABLE tunnels (id TEXT PRIMARY KEY);",
    )
    .expect("create the three gated tables");
    for (table, n) in ["drawers", "kg_facts", "tunnels"].into_iter().zip(rows) {
        for i in 0..n {
            conn.execute(
                &format!("INSERT INTO {table} VALUES (?1);"),
                [format!("{table}-{i}")],
            )
            .expect("insert a fixture row");
        }
    }
    drop(conn);
    assert_eq!(
        detect_estate_file_state(&path),
        EstateFileState::Plaintext,
        "the source fixture must classify as plaintext"
    );
    path
}

/// The count after a successful export fails, and the destination must not survive
/// the failed run. The source has no `recall_trace`, so `convert` exports three tables,
/// writes the destination, and then `verification_counts` fails on `recall_trace`. The
/// CLI exits 1 and prints that error on stderr. The error names neither path: its
/// Display is `estate encryption {step} failed: {detail}`, and the detail is SQLite's
/// text for the missing table. So the in-process twin's text is the CLI's text. The
/// destination and its `-wal`, `-shm` and `-journal` siblings are all absent afterwards,
/// the key hex is not printed, and the source keeps its bytes.
#[test]
fn a_failed_count_after_export_exits_1_and_removes_the_destination() {
    let scratch = Scratch::new("count-failure-removes-dest");
    let source = plaintext_source_without_recall_trace(scratch.path(), [3, 1, 4]);
    let before = std::fs::read(&source).expect("read the source fixture");
    let key_hex = "ab".repeat(32);
    let key = decode_hex(&key_hex);

    // The twin runs the export and then the count that `convert` runs, in process, on a
    // second destination. Its error is the text the CLI must print.
    let twin = scratch.path().join("twin.sqlite");
    export_encrypted_copy(&source, &twin, &key).expect("the export of the source succeeds");
    let twin_error = verification_counts(&twin, Some(&key))
        .expect_err("the count of recall_trace must fail on a source without it");
    let expected_stderr = format!("{twin_error}\n");

    let dest = scratch.path().join("dest.sqlite");
    let out = run_convert(&source, &dest, &key_hex);

    let mut breaches = export_refusal_breaches("count failure", &out, &expected_stderr, &key_hex);
    for leftover in [
        dest.clone(),
        PathBuf::from(format!("{}-wal", dest.display())),
        PathBuf::from(format!("{}-shm", dest.display())),
        PathBuf::from(format!("{}-journal", dest.display())),
    ] {
        if std::fs::symlink_metadata(&leftover).is_ok() {
            breaches.push(format!("a file is left at {}", leftover.display()));
            let _ = std::fs::remove_file(&leftover);
        }
    }
    match std::fs::read(&source) {
        Ok(bytes) if bytes == before => {}
        Ok(_) => breaches.push("source bytes changed".to_string()),
        Err(e) => breaches.push(format!("source unreadable after the run: {e}")),
    }
    expect_no_breaches(breaches);
}
