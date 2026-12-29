// codechi:test rit
//! The open-step races, in their `open_step_gates` module (`test-support`).

use super::*;

// ─────────────────────────────────────────────────────────────────
// Races at a fixed step (the open-step hook, `test-support` only)
// ─────────────────────────────────────────────────────────────────

/// Gates that act on the file system at a fixed step of `admit` through
/// `SqliteStorage::with_open_step_hook`, so each race runs the same way every
/// time. The hook is a test seam that exists only with the `test-support`
/// feature, so these gates do too.
#[cfg(feature = "test-support")]
mod open_step_gates {
    use super::*;
    use persistence_kit::SqliteOpenStep;
    use std::cell::Cell;
    use std::rc::Rc;

    /// The committed `-wal` bytes of a crashed writer: the
    /// `zero_length_main_beside_committed_wal` fixture, built in a scratch
    /// directory of its own (named `tag`) so the estate under test is untouched.
    fn committed_wal_bytes(tag: &str) -> Vec<u8> {
        let donor = ScratchDir::new(tag);
        let (_, _, wal) = zero_length_main_beside_committed_wal(&donor, EstateEncryptionConfig::plaintext(), None);
        wal
    }

    /// A-17, first pass: `admit` on a zero-length main file with no `-wal`
    /// passes the check before the open. After the open, before the second
    /// check, key decision and first SQL, the hook installs a committed `-wal`
    /// beside the main file. The first read of a zero-page database deletes
    /// its `-wal`, so `admit` checks the zero-length-main / `-wal` rule again
    /// before the key decision: `BackendUnavailable` with the refusal text,
    /// the main file still zero bytes and the `-wal` byte-identical. The files
    /// are checked before the outcome.
    #[test]
    fn admit_refuses_a_wal_written_between_the_open_and_the_first_sql() {
        let wal_pinned = committed_wal_bytes("adm_a17_pass1_donor");
        let scratch = ScratchDir::new("adm_a17_pass1");
        let backup = backup_in(&scratch);
        let path = estates_in(&scratch).join("estate.sqlite");
        std::fs::write(&path, b"").expect("create the empty main file");
        assert!(!exists(&sidecar(&path, "-wal")), "precondition: no -wal before the call");

        let fired = Rc::new(Cell::new(0usize));
        let (fired_in, wal_in, target) = (Rc::clone(&fired), wal_pinned.clone(), path.clone());
        let result = SqliteStorage::with_open_step_hook(
            move |step, at| {
                if step == SqliteOpenStep::AdmissionBeforeFirstSql && at == target.as_path() {
                    fired_in.set(fired_in.get() + 1);
                    if fired_in.get() == 1 {
                        std::fs::write(sidecar(at, "-wal"), &wal_in).expect("install the committed -wal");
                    }
                }
            },
            || SqliteStorage::admit(config(&path, &backup, EstateEncryptionConfig::plaintext())),
        );
        let observed = format!(
            "{}; hook fired {} time(s); outcome {}",
            zero_main_wal_observed(&path, &wal_pinned),
            fired.get(),
            admit_outcome(&result)
        );

        assert_eq!(fired.get(), 1, "the hook ran once, before the first SQL of the one pass: {observed}");
        assert_eq!(file_len(&path), 0, "the main file stays zero bytes: {observed}");
        assert!(exists(&sidecar(&path, "-wal")), "the committed -wal is not deleted: {observed}");
        assert!(bytes(&sidecar(&path, "-wal")) == wal_pinned, "the -wal stays byte-identical: {observed}");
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

    /// A-17, second pass: the check runs on every admission pass. The hook's
    /// first call (pass 1, the file decided `Empty`) writes a whole plaintext
    /// estate into the main file, so the shared-lock classification finds
    /// `Plaintext` and the admission restarts. Its second call (pass 2, the
    /// file decided `Plaintext`) truncates the main file to zero bytes and
    /// installs a committed `-wal`, just before pass 2's first SQL. `admit`
    /// must refuse with `BackendUnavailable` and keep the `-wal`
    /// byte-identical; without the check, pass 2's read deletes the `-wal`.
    #[test]
    fn admit_refuses_a_wal_written_before_the_second_passes_first_sql() {
        let wal_pinned = committed_wal_bytes("adm_a17_pass2_donor");
        let estate_donor = ScratchDir::new("adm_a17_pass2_estate");
        let (donor_path, _) = plaintext_rollback_fixture(&estate_donor);
        let estate_bytes = bytes(&donor_path);
        let scratch = ScratchDir::new("adm_a17_pass2");
        let backup = backup_in(&scratch);
        let path = estates_in(&scratch).join("estate.sqlite");
        std::fs::write(&path, b"").expect("create the empty main file");

        let fired = Rc::new(Cell::new(0usize));
        let (fired_in, wal_in, target) = (Rc::clone(&fired), wal_pinned.clone(), path.clone());
        let result = SqliteStorage::with_open_step_hook(
            move |step, at| {
                if step != SqliteOpenStep::AdmissionBeforeFirstSql || at != target.as_path() {
                    return;
                }
                fired_in.set(fired_in.get() + 1);
                match fired_in.get() {
                    1 => std::fs::write(at, &estate_bytes).expect("pass 1: write an estate into the main file"),
                    2 => {
                        std::fs::OpenOptions::new()
                            .write(true)
                            .open(at)
                            .and_then(|f| f.set_len(0))
                            .expect("pass 2: truncate the main file to zero bytes");
                        std::fs::write(sidecar(at, "-wal"), &wal_in).expect("pass 2: install the committed -wal");
                    }
                    _ => {}
                }
            },
            || SqliteStorage::admit(config(&path, &backup, EstateEncryptionConfig::plaintext())),
        );
        let observed = format!(
            "{}; hook fired {} time(s); outcome {}",
            zero_main_wal_observed(&path, &wal_pinned),
            fired.get(),
            admit_outcome(&result)
        );

        assert_eq!(fired.get(), 2, "the hook ran before the first SQL of both passes: {observed}");
        assert_eq!(file_len(&path), 0, "the main file stays zero bytes: {observed}");
        assert!(exists(&sidecar(&path, "-wal")), "the committed -wal is not deleted: {observed}");
        assert!(bytes(&sidecar(&path, "-wal")) == wal_pinned, "the -wal stays byte-identical: {observed}");
        match &result {
            Err(StorageError::BackendUnavailable { reason }) => {
                let path_text = path.to_string_lossy();
                assert!(reason.contains(path_text.as_ref()), "the refusal names the path: {reason}");
                assert!(reason.contains(ZERO_MAIN_WAL_TEXT), "the refusal names the shape: {reason}");
                assert!(reason.contains("nothing was changed"), "the refusal says nothing changed: {reason}");
            }
            _ => panic!("admit must refuse with BackendUnavailable on the second pass: {observed}"),
        }
        assert_eq!(
            snapshot(path.parent().expect("estate directory")).into_keys().collect::<Vec<_>>(),
            vec![PathBuf::from("estate.sqlite"), PathBuf::from("estate.sqlite-wal")],
            "admit created nothing beside the main file and the -wal"
        );
    }

    /// The hook and the second zero-length-main / `-wal` check run BEFORE the
    /// key decision. An install-key estate whose `db.key` is gone would fail
    /// the key decision; the hook truncates the main file to zero bytes and
    /// installs a committed `-wal`, so `admit` must refuse with the
    /// zero-length-main text, not the unreadable-key text, and keep the files.
    #[test]
    fn second_wal_check_runs_before_the_key_decision() {
        let wal_pinned = committed_wal_bytes("adm_wal_before_key_donor");
        let scratch = ScratchDir::new("adm_wal_before_key");
        let (dir, path, backup) = install_key_rollback_fixture(&scratch);
        let key_path = install_key_path(&dir);
        std::fs::remove_file(&key_path).expect("remove db.key");

        let fired = Rc::new(Cell::new(0usize));
        let (fired_in, wal_in, target) = (Rc::clone(&fired), wal_pinned.clone(), path.clone());
        let result = SqliteStorage::with_open_step_hook(
            move |step, at| {
                if step != SqliteOpenStep::AdmissionBeforeFirstSql || at != target.as_path() {
                    return;
                }
                fired_in.set(fired_in.get() + 1);
                if fired_in.get() == 1 {
                    std::fs::OpenOptions::new()
                        .write(true)
                        .open(at)
                        .and_then(|f| f.set_len(0))
                        .expect("truncate the main file to zero bytes");
                    std::fs::write(sidecar(at, "-wal"), &wal_in).expect("install the committed -wal");
                }
            },
            || SqliteStorage::admit(config(&path, &backup, EstateEncryptionConfig::plaintext())),
        );
        let observed = format!(
            "{}; hook fired {} time(s); outcome {}",
            zero_main_wal_observed(&path, &wal_pinned),
            fired.get(),
            admit_outcome(&result)
        );

        assert_eq!(fired.get(), 1, "the hook ran once, before the key decision: {observed}");
        assert_eq!(file_len(&path), 0, "the main file stays zero bytes: {observed}");
        assert!(exists(&sidecar(&path, "-wal")), "the committed -wal is not deleted: {observed}");
        assert!(bytes(&sidecar(&path, "-wal")) == wal_pinned, "the -wal stays byte-identical: {observed}");
        match &result {
            Err(StorageError::BackendUnavailable { reason }) => {
                assert!(reason.contains(ZERO_MAIN_WAL_TEXT), "the refusal names the shape: {reason}");
                let key_text = key_path.to_string_lossy();
                assert!(!reason.contains(key_text.as_ref()), "the key decision did not run first: {reason}");
                assert!(!reason.contains("cannot be read"), "the key decision did not run first: {reason}");
            }
            _ => panic!("admit must refuse with BackendUnavailable: {observed}"),
        }
    }
}
