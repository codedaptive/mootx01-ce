// codechi:test zut
//! Gates in `export_encrypted_copy` that run before anything is opened or created.
//!
//! The source must be plaintext first. The key must be 32 bytes next, and a
//! wrong-length key is refused with the same keying error `open_raw` gives,
//! before the source is opened and before any destination file exists. An empty
//! destination is refused with an attach error before the source is opened, so
//! the source's WAL is not checkpointed. Every test works in its own temp
//! directory and never touches a real estate path.

use super::*;
use crate::test_support::{entry_names, plaintext_source};
use std::path::{Path, PathBuf};

/// A fresh, empty directory unique to `tag`. Same shape as `open_raw_key_tests::tmp_dir`.
fn tmp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("estate-export-key-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The byte every key in this file is made of. Its hex is `abab...`, so a
/// substring check against that hex means something.
const KEY_BYTE: u8 = 0xAB;

/// The exact refusal for a key whose length is not 32 bytes. `open_raw` returns
/// the same error for such a key. It is built directly, so the expected value
/// does not depend on the `sqlite_error` helper.
fn wrong_length_refusal() -> MigrationError {
    MigrationError::Sqlite {
        step: "keying".into(),
        detail: "the key is not a 32-byte raw key".into(),
    }
}

/// `path` with `suffix` appended to its file name, as SQLite names a sibling
/// (`export.sqlite-wal`).
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// A plaintext estate whose last rows are still in `-wal` when this returns.
/// The first checkpoint moves the schema and one row into the main file, so the
/// main file holds the plaintext header. The second insert is committed to the
/// WAL and not checkpointed. The returned connection must stay open: closing the
/// last connection checkpoints the WAL and deletes it.
fn plaintext_source_with_live_wal(dir: &Path) -> (PathBuf, Connection) {
    let path = dir.join("estate.sqlite");
    let conn = sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap();
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         CREATE TABLE drawers (id TEXT PRIMARY KEY);
         INSERT INTO drawers VALUES ('a');
         PRAGMA wal_checkpoint(TRUNCATE);
         INSERT INTO drawers VALUES ('b'), ('c');",
    )
    .unwrap();
    (path, conn)
}

/// Runs the export with a key of `len` bytes into a fresh directory and checks
/// the refusal. The result must be the exact keying error. No destination and no
/// SQLite sibling (`-wal`, `-shm`, `-journal`) may exist afterwards, and the
/// directory listing must be unchanged. The error's Display and Debug text must
/// carry no hex of the key. Every check runs, so one run reports every failure.
fn assert_wrong_length_key_is_refused(tag: &str, len: usize) {
    let dir = tmp_dir(tag);
    let source = plaintext_source(&dir);
    let destination = dir.join("export.sqlite");
    let key = vec![KEY_BYTE; len];
    let entries_before = entry_names(&dir);

    let result = export_encrypted_copy(&source, &destination, &key);

    let mut failures: Vec<String> = Vec::new();
    let expected: MigrationResult<()> = Err(wrong_length_refusal());
    if result != expected {
        failures.push(format!("{len}-byte key: expected {expected:?}, got {result:?}"));
    }
    if let Err(e) = &result {
        // An empty key has no hex, and `contains("")` is always true, so the
        // hex checks apply only when the key has bytes to leak.
        if !key.is_empty() {
            let whole = key_hex(&key);
            let texts = [e.to_string(), format!("{e:?}")];
            for text in &texts {
                if text.contains(&whole) {
                    failures.push(format!("{len}-byte key: full key hex in {text}"));
                }
                for window in key.windows(4) {
                    let fragment = key_hex(window);
                    if text.contains(&fragment) {
                        failures.push(format!("{len}-byte key: key fragment {fragment} in {text}"));
                    }
                }
            }
        }
    }
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let leftover = with_suffix(&destination, suffix);
        if leftover.exists() {
            failures.push(format!("{len}-byte key left {}", leftover.display()));
        }
    }
    let entries_after = entry_names(&dir);
    if entries_after != entries_before {
        failures.push(format!(
            "{len}-byte key changed the directory: before {entries_before:?}, after {entries_after:?}"
        ));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A 31-byte key is refused with the keying error, and nothing is created.
#[test]
fn thirty_one_byte_key_is_refused_with_the_keying_error() {
    assert_wrong_length_key_is_refused("key-31", 31);
}

/// A 33-byte key is refused with the keying error, and nothing is created.
#[test]
fn thirty_three_byte_key_is_refused_with_the_keying_error() {
    assert_wrong_length_key_is_refused("key-33", 33);
}

/// An empty key is refused with the keying error, and nothing is created. An
/// empty slice is not a key length this crate accepts.
#[test]
fn empty_key_is_refused_with_the_keying_error() {
    assert_wrong_length_key_is_refused("key-empty", 0);
}

/// A 32-byte key still exports. The copy classifies as `Ciphertext`, and it
/// opens with the same key and holds every row of the source.
#[test]
fn thirty_two_byte_key_exports_a_ciphertext_copy() {
    let dir = tmp_dir("export-32");
    let source = plaintext_source(&dir);
    let destination = dir.join("export.sqlite");
    let key = vec![KEY_BYTE; INSTALL_KEY_BYTE_COUNT];

    export_encrypted_copy(&source, &destination, &key).expect("a 32-byte key exports");

    assert_eq!(
        detect_estate_file_state(&destination),
        EstateFileState::Ciphertext,
        "the copy must classify as ciphertext"
    );
    let conn = open_raw(&destination, Some(key.as_slice()))
        .expect("the copy opens with the same 32-byte key");
    let rows: i64 = conn
        .query_row("SELECT COUNT(*) FROM drawers", [], |r| r.get(0))
        .expect("the copy holds the drawers table");
    assert_eq!(rows, 3, "the copy must hold every row of the source");
    drop(conn);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The source gate runs first. A source that is not plaintext is refused with
/// `SourceNotPlaintext` even when the key is also the wrong length, and no
/// destination is created.
#[test]
fn non_plaintext_source_is_refused_before_the_key_length_is_checked() {
    let dir = tmp_dir("source-gate-first");
    let source = dir.join("estate.sqlite");
    // Not a SQLite header, so `detect_estate_file_state` reads it as `Ciphertext`.
    std::fs::write(&source, vec![0x55u8; 100]).unwrap();
    let destination = dir.join("export.sqlite");
    let key = vec![KEY_BYTE; 31];

    let result = export_encrypted_copy(&source, &destination, &key);

    let expected: MigrationResult<()> = Err(MigrationError::SourceNotPlaintext {
        path: source.display().to_string(),
    });
    assert_eq!(result, expected);
    assert!(
        !destination.exists(),
        "a refused export created {}",
        destination.display()
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The key is checked before the destination. A 31-byte key with an empty
/// destination gets the keying error, not the attach error for the empty path.
#[test]
fn wrong_length_key_is_refused_before_an_empty_destination_is_read() {
    let dir = tmp_dir("key-before-destination");
    let source = plaintext_source(&dir);
    let key = vec![KEY_BYTE; 31];

    let result = export_encrypted_copy(&source, Path::new(""), &key);

    let expected: MigrationResult<()> = Err(wrong_length_refusal());
    assert_eq!(result, expected);
    let _ = std::fs::remove_dir_all(&dir);
}

/// An empty destination is refused with the attach error before the source is
/// opened. The source's live WAL keeps its size, because the checkpoint that
/// would move its frames into the main file never runs. The main file keeps its
/// bytes, and no directory entry is created.
#[test]
fn empty_destination_is_refused_with_the_attach_error_before_the_source_is_opened() {
    let dir = tmp_dir("empty-destination");
    let (source, live_writer) = plaintext_source_with_live_wal(&dir);
    let wal = with_suffix(&source, "-wal");
    assert_eq!(
        detect_estate_file_state(&source),
        EstateFileState::Plaintext,
        "the fixture must be a plaintext estate"
    );
    let wal_before = std::fs::metadata(&wal)
        .expect("the fixture must have a -wal")
        .len();
    assert!(wal_before > 0, "the fixture must leave frames in the -wal");
    let main_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(&dir);
    let key = vec![KEY_BYTE; INSTALL_KEY_BYTE_COUNT];

    let result = export_encrypted_copy(&source, Path::new(""), &key);

    let mut failures: Vec<String> = Vec::new();
    // The text Swift gives for an empty path. Built the way the NUL refusal in
    // tests/exec_error_text.rs builds its expected error, with an empty token.
    let expected: MigrationResult<()> = Err(MigrationError::Sqlite {
        step: "attach".into(),
        detail: "unrecognized token: \"'\"".into(),
    });
    if result != expected {
        failures.push(format!("expected {expected:?}, got {result:?}"));
    }
    let wal_after = std::fs::metadata(&wal).map(|m| m.len()).unwrap_or(0);
    if wal_after != wal_before {
        failures.push(format!(
            "source -wal changed from {wal_before} to {wal_after} bytes"
        ));
    }
    if std::fs::read(&source).unwrap() != main_before {
        failures.push("source main file bytes changed".to_string());
    }
    let entries_after = entry_names(&dir);
    if entries_after != entries_before {
        failures.push(format!(
            "directory changed: before {entries_before:?}, after {entries_after:?}"
        ));
    }
    drop(live_writer);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    let _ = std::fs::remove_dir_all(&dir);
}
