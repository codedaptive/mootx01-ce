// codechi:test zut
//! V14 and V15: the key and the source are checked before the destination is.

use super::support::{
    check_bytes_unchanged, check_entries_unchanged, plaintext_source, KEY, KEY_BYTE,
};
use crate::test_support::{entry_names, Scratch};
use crate::*;

/// V14. A wrong-length key is refused with the keying error before the destination
/// is checked, even when the destination names the source. The step order holds:
/// the key is checked before the same-file check, so the source is not opened.
#[test]
fn wrong_length_key_with_destination_equal_to_source_is_a_keying_error() {
    let scratch = Scratch::new("key-before-same-file");
    let source = plaintext_source(scratch.path());
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());
    let key = vec![KEY_BYTE; 31];

    let result = export_encrypted_copy(&source, &source, &key);

    let mut failures = Vec::new();
    let expected: MigrationResult<()> = Err(MigrationError::Sqlite {
        step: "keying".into(),
        detail: "the key is not a 32-byte raw key".into(),
    });
    if result != expected {
        failures.push(format!("expected {expected:?}, got {result:?}"));
    }
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// V15. A source that is not plaintext is refused with `SourceNotPlaintext` before
/// the destination is looked at, so an existing file at the destination is neither
/// read nor removed.
#[test]
fn non_plaintext_source_with_an_existing_destination_is_source_not_plaintext() {
    let scratch = Scratch::new("source-gate-first-existing");
    let source = scratch.path().join("estate.sqlite");
    // Not a SQLite header, so `detect_estate_file_state` reads it as `Ciphertext`.
    std::fs::write(&source, vec![0x55u8; 100]).unwrap();
    let source_before = std::fs::read(&source).unwrap();
    let dest = scratch.path().join("export.sqlite");
    let note: &[u8] = b"keep";
    std::fs::write(&dest, note).unwrap();
    let entries_before = entry_names(scratch.path());

    let result = export_encrypted_copy(&source, &dest, &KEY);

    let mut failures = Vec::new();
    let expected: MigrationResult<()> = Err(MigrationError::SourceNotPlaintext {
        path: source.display().to_string(),
    });
    if result != expected {
        failures.push(format!("expected {expected:?}, got {result:?}"));
    }
    check_bytes_unchanged(&dest, note, &mut failures);
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
