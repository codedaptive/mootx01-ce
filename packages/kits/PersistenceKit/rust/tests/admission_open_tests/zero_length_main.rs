// codechi:test rit
//! A zero-length main file beside a committed or non-regular `-wal` is refused by `admit`.

use super::*;

// ─────────────────────────────────────────────────────────────────
// A zero-length main file beside a committed -wal
// ─────────────────────────────────────────────────────────────────

/// `admit` on `config` must refuse the zero-length main beside a committed
/// `-wal` with `BackendUnavailable` before any SQL, leaving the main file
/// (0 B) and the `-wal` (exact bytes) unchanged. The files are checked before
/// the outcome.
fn assert_zero_main_wal_admission_refused(config: EstateConfiguration, path: &Path, wal_pinned: &[u8]) {
    let result = SqliteStorage::admit(config);
    let observed = format!("{}; outcome {}", zero_main_wal_observed(path, wal_pinned), admit_outcome(&result));

    assert_eq!(std::fs::metadata(path).map(|m| m.len()).ok(), Some(0), "the main file stays zero bytes: {observed}");
    assert!(exists(&sidecar(path, "-wal")), "the committed -wal is not deleted: {observed}");
    assert!(bytes(&sidecar(path, "-wal")) == wal_pinned, "the -wal stays byte-identical: {observed}");
    match &result {
        Err(StorageError::BackendUnavailable { reason }) => {
            let path_text = path.to_string_lossy();
            assert!(reason.contains(path_text.as_ref()), "the refusal names the path: {reason}");
            assert!(reason.contains(ZERO_MAIN_WAL_TEXT), "the refusal names the shape: {reason}");
            assert!(reason.contains("nothing was changed"), "the refusal says nothing changed: {reason}");
        }
        _ => panic!("admit must refuse with BackendUnavailable: {observed}"),
    }
}

/// The admit outcome, plaintext and keyed: a zero-length main file beside a
/// `-wal` holding frames committed under the same encryption is refused with
/// `BackendUnavailable` naming the path and the shape, and nothing changes.
#[test]
fn zero_length_main_beside_committed_wal_is_refused_by_admit() {
    let key = configured_key();
    let arms = [
        ("plaintext", EstateEncryptionConfig::plaintext(), None),
        ("keyed", EstateEncryptionConfig::full_database_with_key(key.clone()), Some(key.as_slice())),
    ];
    for (label, encryption, raw_key) in arms {
        let scratch = ScratchDir::new(&format!("adm_zero_main_wal_outcome_{label}"));
        let (path, backup, wal_pinned) = zero_length_main_beside_committed_wal(&scratch, encryption.clone(), raw_key);
        assert_zero_main_wal_admission_refused(config(&path, &backup, encryption), &path, &wal_pinned);
    }
}

/// `admit` with a configured key on a zero-length main file whose `-wal` holds
/// committed frames written under that key: a keyed admission would reach a
/// read, and the read deletes the `-wal` of a zero-page database, so the
/// admission refuses with `BackendUnavailable` before any SQL and nothing
/// changes.
#[test]
fn zero_length_main_beside_committed_wal_keyed_admit_is_not_empty() {
    let scratch = ScratchDir::new("adm_zero_main_wal_admit");
    let key = configured_key();
    let (path, backup, wal_pinned) = zero_length_main_beside_committed_wal(
        &scratch,
        EstateEncryptionConfig::full_database_with_key(key.clone()),
        Some(&key),
    );
    assert_zero_main_wal_admission_refused(
        config(&path, &backup, EstateEncryptionConfig::full_database_with_key(key)),
        &path,
        &wal_pinned,
    );
}

/// The same shape under the install key: `db.key` is present, so a plaintext
/// configuration's admission would key the connection with it and read. It
/// refuses with `BackendUnavailable` before any SQL, and nothing changes.
#[test]
fn zero_length_main_beside_committed_wal_install_key_admit_is_refused() {
    let scratch = ScratchDir::new("adm_zero_main_wal_ik");
    let backup = backup_in(&scratch);
    let key = create_install_key(&estates_in(&scratch), &backup).expect("create install key");
    let (path, backup, wal_pinned) =
        zero_length_main_beside_committed_wal(&scratch, EstateEncryptionConfig::plaintext(), Some(&key));
    assert_zero_main_wal_admission_refused(
        config(&path, &backup, EstateEncryptionConfig::plaintext()),
        &path,
        &wal_pinned,
    );
}

/// A zero-length main file beside a `-wal` that is zero bytes but not a
/// regular file with one link: a symbolic link to an empty file, or an empty
/// regular file with a second hard link. Neither is the `Empty` identity (the
/// `-wal` must be absent or a zero-length regular file with one link), so
/// `admit` refuses it with the zero-length-main refusal before the open. The
/// main file stays zero bytes, the `-wal` keeps its `lstat` type and link
/// count, and the file it reaches stays empty.
#[cfg(unix)]
#[test]
fn zero_length_main_beside_an_empty_wal_that_is_not_a_single_link_regular_file_is_refused() {
    use std::os::unix::fs::MetadataExt;

    for shape in ["symlink", "two-links"] {
        let scratch = ScratchDir::new(&format!("adm_zero_main_wal_{shape}"));
        let backup = backup_in(&scratch);
        let dir = estates_in(&scratch);
        let path = dir.join("estate.sqlite");
        let wal = sidecar(&path, "-wal");
        let other = dir.join("other-empty.bin");
        std::fs::write(&path, b"").expect("create the empty main file");
        std::fs::write(&other, b"").expect("create the empty other file");
        if shape == "symlink" {
            std::os::unix::fs::symlink(&other, &wal)
                .unwrap_or_else(|e| panic!("{shape}: the test must put a symbolic link at the -wal: {e}"));
        } else {
            std::fs::hard_link(&other, &wal).unwrap_or_else(|e| panic!("{shape}: the test must hard-link the -wal: {e}"));
        }
        // The -wal's lstat file type and link count, and the main and other
        // file sizes, as one comparable string.
        let shape_now = || {
            let wal_shape = match std::fs::symlink_metadata(&wal) {
                Ok(m) => format!("type {:o} links {}", m.mode() & S_IFMT, m.nlink()),
                Err(_) => "absent".to_string(),
            };
            let size = |p: &Path| std::fs::symlink_metadata(p).map(|m| m.len().to_string()).unwrap_or_else(|_| "absent".into());
            format!("-wal {wal_shape}; main {} B; other {} B", size(&path), size(&other))
        };
        let before = shape_now();
        let expected_links = if shape == "symlink" { 1 } else { 2 };
        assert!(
            before.contains(&format!("links {expected_links}")),
            "{shape}: precondition: the -wal is the shape under test: {before}"
        );

        let result = SqliteStorage::admit(config(&path, &backup, EstateEncryptionConfig::plaintext()));
        let observed = format!("{}; outcome {}", shape_now(), admit_outcome(&result));
        match &result {
            Err(StorageError::BackendUnavailable { reason }) => {
                let path_text = path.to_string_lossy();
                assert!(reason.contains(path_text.as_ref()), "{shape}: the refusal names the path: {reason}");
                assert!(reason.contains(ZERO_MAIN_WAL_TEXT), "{shape}: the refusal names the shape: {reason}");
                assert!(reason.contains("nothing was changed"), "{shape}: the refusal says nothing changed: {reason}");
            }
            _ => panic!("{shape}: admit must refuse with BackendUnavailable: {observed}"),
        }
        drop(result);
        assert_eq!(shape_now(), before, "{shape}: admit must change nothing");
    }
}
