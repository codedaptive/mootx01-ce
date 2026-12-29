// codechi:test zut
//! Export, verification of the encrypted copy, and the swap that puts it in place.

use crate::*;
use super::support::*;
use crate::test_support::make_plaintext_estate;

#[test]
fn export_produces_openable_ciphertext_with_matching_counts() {
    let dir = tmp_dir("export");
    let estate = make_plaintext_estate(&dir, 20);
    let copy = dir.join("estate.sqlite.encrypting");

    export_encrypted_copy(&estate, &copy, &KEY).unwrap();
    assert_eq!(detect_estate_file_state(&copy), EstateFileState::Ciphertext);

    let counts = verify_encrypted_copy(&estate, &copy, &KEY).unwrap();
    assert_eq!(counts.drawers, 20);
    assert_eq!(counts.kg_facts, 6);
    assert_eq!(counts.tunnels, 2);
    assert_eq!(counts.recall_traces, 0);
    // Source stays plaintext and untouched.
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Plaintext);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn export_refuses_ciphertext_source_and_wrong_key_errors() {
    let dir = tmp_dir("refuse");
    let estate = make_plaintext_estate(&dir, 5);
    let copy = dir.join("estate.sqlite.encrypting");
    export_encrypted_copy(&estate, &copy, &KEY).unwrap();

    // Refuse to double-wrap an already-encrypted estate.
    let again = dir.join("again.sqlite");
    assert!(export_encrypted_copy(&copy, &again, &KEY).is_err());
    assert!(!again.exists(), "a refused export must leave nothing behind");

    // A wrong key must error, never read as zero counts.
    assert!(verification_counts(&copy, Some(&[9u8; 32])).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A missing-row mismatch rejects the copy, leaves no copy family, and preserves
/// the plaintext source bytes so a retry cannot adopt a condemned copy.
#[test]
fn damaged_copy_is_rejected_and_deleted_original_survives() {
    let dir = tmp_dir("damaged");
    let _cleanup = TestDirectory(dir.clone());
    let estate = make_plaintext_estate(&dir, 20);
    let before = std::fs::read(&estate).unwrap();
    let copy = dir.join("estate.sqlite.encrypting");
    export_encrypted_copy(&estate, &copy, &KEY).unwrap();

    // Model a partial export: rows missing, file still a valid
    // encrypted database.
    let conn = open_raw(&copy, Some(&KEY)).unwrap();
    conn.execute_batch(
        "DELETE FROM drawers WHERE rowid IN (SELECT rowid FROM drawers LIMIT 3);",
    )
    .unwrap();
    drop(conn);

    assert!(matches!(
        verify_encrypted_copy(&estate, &copy, &KEY),
        Err(MigrationError::VerificationFailed { .. })
    ));
    assert!(!copy.exists(), "a rejected copy must be deleted, never left for a later swap");
    for suffix in ["-wal", "-shm", "-journal"] {
        assert!(std::fs::symlink_metadata(sibling(&copy, suffix)).is_err());
    }
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Plaintext);
    assert_eq!(verification_counts(&estate, None).unwrap().drawers, 20);
    assert_eq!(std::fs::read(&estate).unwrap(), before);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The headline-count read is the last step of `verify_encrypted_copy`, and it runs
/// after the layered checks. Every other failing layer deletes the copy, because a
/// condemned copy must not be left where a retry could adopt it, so this read deletes
/// it too. The source keeps its bytes at its path.
#[test]
fn a_headline_count_read_error_deletes_the_copy() {
    let dir = tmp_dir("headline-count-read");
    let estate = make_estate_without_recall_trace(&dir);
    assert_eq!(
        detect_estate_file_state(&estate),
        EstateFileState::Plaintext,
        "fixture: the estate must be plaintext"
    );
    let copy = dir.join("estate.sqlite.encrypting");
    export_encrypted_copy(&estate, &copy, &KEY).unwrap();
    let before = std::fs::read(&estate).unwrap();

    let err = verify_encrypted_copy(&estate, &copy, &KEY).unwrap_err();

    assert!(
        matches!(&err, MigrationError::Sqlite { step, .. } if step == "count recall_trace"),
        "the count of recall_trace must fail, got {err:?}"
    );
    assert!(
        std::fs::symlink_metadata(&copy).is_err(),
        "a copy that failed verification must be deleted"
    );
    for suffix in ["-wal", "-shm", "-journal"] {
        assert!(
            std::fs::symlink_metadata(sibling(&copy, suffix)).is_err(),
            "no {suffix} sibling may be left beside a deleted copy"
        );
    }
    assert_eq!(std::fs::read(&estate).unwrap(), before, "the source keeps its bytes");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn swap_places_ciphertext_at_canonical_path_and_retains_plaintext_aside() {
    let dir = tmp_dir("swap");
    let estate = make_plaintext_estate(&dir, 20);
    let copy = dir.join("estate.sqlite.encrypting");
    export_encrypted_copy(&estate, &copy, &KEY).unwrap();
    verify_encrypted_copy(&estate, &copy, &KEY).unwrap();

    let files = swap_in_encrypted_copy_reporting(&estate, &copy, &default_trash()).unwrap();
    // The default seam retains rather than trashes, and says so.
    assert!(files.trashed_original_url.is_none());
    let retained = std::path::PathBuf::from(
        files.untrashed_original_path.expect("retained path reported"),
    );

    // Canonical path now holds ciphertext that opens with the key.
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Ciphertext);
    assert_eq!(verification_counts(&estate, Some(&KEY)).unwrap().drawers, 20);
    // The retained original is a complete readable plaintext estate.
    assert_eq!(
        detect_estate_file_state(&retained),
        EstateFileState::Plaintext
    );
    assert_eq!(
        verification_counts(&retained, None).unwrap().drawers,
        20
    );
    // No leftover working copy.
    assert!(!copy.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn failed_swap_unwinds_to_the_plaintext_original() {
    use std::os::unix::fs::PermissionsExt;
    // Root links into a 0o555 directory, so the aside hard link never fails and
    // the unwind this test drives is never reached.
    if skip_if_root(
        "failed_swap_unwinds_to_the_plaintext_original",
        "a 0o555 directory does not stop root from writing into it, so this gate proves nothing as root",
    ) {
        return;
    }
    let dir = tmp_dir("unwind");
    let estate = make_plaintext_estate(&dir, 20);
    let copy = dir.join("estate.sqlite.encrypting");
    export_encrypted_copy(&estate, &copy, &KEY).unwrap();

    // A read-only estate directory fails the aside hard link at step 2 of the
    // swap, before the canonical entry is touched. This exercises the
    // hard-link unwind, not the rename-failure unwind at step 3.
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let result = swap_in_encrypted_copy_reporting(&estate, &copy, &default_trash());
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();

    assert!(result.is_err());
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Plaintext);
    assert_eq!(verification_counts(&estate, None).unwrap().drawers, 20);
    let _ = std::fs::remove_dir_all(&dir);
}
