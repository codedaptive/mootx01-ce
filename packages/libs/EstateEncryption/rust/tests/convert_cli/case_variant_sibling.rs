// codechi:test zut
//! A case variant of an absent source sibling, on a case-insensitive volume, exits 1
//! and leaves no file.

use std::path::{Path, PathBuf};

use estate_encryption::{detect_estate_file_state, EstateFileState};

use crate::common::announce_skip;

use super::support::{
    expect_no_breaches, export_refusal_breaches, run_convert, Scratch, SAME_FILE_LINE,
};

/// True when `dir` is on a case-insensitive volume: a file made as `probe` is found
/// as `PROBE`. The default macOS volume (APFS) is; a Linux ext4 or tmpfs is not. The
/// probe file is removed before this returns.
fn volume_is_case_insensitive(dir: &Path) -> bool {
    let probe = dir.join("probe");
    std::fs::write(&probe, b"x").expect("write the probe file");
    let found = std::fs::symlink_metadata(dir.join("PROBE")).is_ok();
    std::fs::remove_file(&probe).expect("remove the probe file");
    found
}

/// A plaintext estate in WAL mode at `dir/source.sqlite`, checkpointed and closed so
/// SQLite has removed its `-wal` and `-shm`. Any that remain are removed here, so the
/// source's sibling names are free when the test starts.
fn wal_source_without_siblings(dir: &Path) -> PathBuf {
    let path = dir.join("source.sqlite");
    let conn = estate_encryption::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open the WAL source fixture");
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         CREATE TABLE drawers (id TEXT PRIMARY KEY);
         INSERT INTO drawers VALUES ('a'), ('b'), ('c');
         PRAGMA wal_checkpoint(TRUNCATE);",
    )
    .expect("seed the WAL source fixture");
    drop(conn);
    for suffix in ["-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
    assert_eq!(
        detect_estate_file_state(&path),
        EstateFileState::Plaintext,
        "the WAL source fixture must classify as plaintext"
    );
    path
}

/// A case variant of an absent source sibling, on a case-insensitive volume. The
/// source is a checkpointed WAL-mode estate with no `-wal` or `-shm`. `convert S
/// S-WAL <key>` and `convert S s-shm <key>` name those siblings in another case:
/// the same file for SQLite on such a volume, a different string for every check
/// that compares spellings. Each exits 1 with the same-file refusal, the source
/// keeps its bytes, and no file is left at the source's `-wal` or `-shm` (looked up
/// in either case), so the source's live sibling is never created or unlinked.
///
/// On a case-sensitive volume (a Linux temp dir) the two spellings name different
/// files and there is nothing to refuse, so the test returns early without
/// asserting; the probe says which kind of volume ran.
#[test]
fn a_case_variant_of_an_absent_source_sibling_exits_1_and_leaves_no_file() {
    let scratch = Scratch::new("case-variant-sibling");
    if !volume_is_case_insensitive(scratch.path()) {
        announce_skip(
            "a_case_variant_of_an_absent_source_sibling_exits_1_and_leaves_no_file",
            "the temp volume is case-sensitive: the case-variant guard is not exercised",
        );
        return;
    }
    let source = wal_source_without_siblings(scratch.path());
    let before = std::fs::read(&source).expect("read the source fixture");
    let key_hex = "ab".repeat(32);

    let mut breaches = Vec::new();
    for (label, dest_name) in [
        ("S-WAL", "source.sqlite-WAL"),
        ("s-shm", "SOURCE.sqlite-shm"),
    ] {
        let dest = scratch.path().join(dest_name);

        let out = run_convert(&source, &dest, &key_hex);

        breaches.extend(export_refusal_breaches(label, &out, SAME_FILE_LINE, &key_hex));
        for leftover in [
            dest.clone(),
            PathBuf::from(format!("{}-wal", source.display())),
            PathBuf::from(format!("{}-shm", source.display())),
        ] {
            if std::fs::symlink_metadata(&leftover).is_ok() {
                breaches.push(format!("{label}: a file is left at {}", leftover.display()));
                let _ = std::fs::remove_file(&leftover);
            }
        }
    }
    match std::fs::read(&source) {
        Ok(bytes) if bytes == before => {}
        Ok(_) => breaches.push("source bytes changed".to_string()),
        Err(e) => breaches.push(format!("source unreadable after the run: {e}")),
    }
    if detect_estate_file_state(&source) != EstateFileState::Plaintext {
        breaches.push("source no longer classifies as plaintext".to_string());
    }
    expect_no_breaches(breaches);
}
