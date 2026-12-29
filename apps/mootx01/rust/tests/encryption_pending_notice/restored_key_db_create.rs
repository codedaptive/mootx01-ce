// codechi:test rit
//! The restored-key notice on the `db create` side: said for a key restored from
//! a surviving backup record, not for a freshly minted key.

use super::estate_setup::encrypted_estate;
use super::notices::RESTORED_NOTICE;
use super::scratch::{backup_records, run, stderr_of, Scratch, ESTATE};

/// Restore case, db side: a `db create` that restores the estate key from a backup
/// record already on file says so on stderr, and restores the key the record
/// holds. The estate is unregistered and its directory deleted while the record
/// stays, so the create finds no directory and restores the key from the record.
#[test]
fn db_create_with_a_surviving_backup_says_the_key_was_restored_on_stderr() {
    let s = Scratch::new();
    encrypted_estate(&s);
    let minted = std::fs::read(s.key_path()).expect("setup: read the minted db.key");
    let out = run(&s, &["db", "unregister", ESTATE]);
    assert_eq!(out.status.code(), Some(0), "setup: db unregister must succeed:\n{}", stderr_of(&out));
    std::fs::remove_dir_all(s.estate_dir()).expect("setup: remove the estate directory");
    assert_eq!(backup_records(&s), 1, "setup: only the backup record survives");

    let out = run(&s, &["db", "create", ESTATE, "--no-sensitive-tiers"]);
    assert_eq!(out.status.code(), Some(0), "db create must succeed:\n{}", stderr_of(&out));
    assert!(
        stderr_of(&out).lines().any(|line| line == RESTORED_NOTICE),
        "db create names the restored key on stderr:\n{}",
        stderr_of(&out)
    );
    assert_eq!(
        std::fs::read(s.key_path()).expect("db.key is back"),
        minted,
        "the restored key is the one the record held"
    );
    assert_eq!(backup_records(&s), 1, "the restore writes no second backup record");
}

/// Negative case, db side: a `db create` on a fresh directory mints its key
/// and does not report a restored one. The record it writes is the only backup
/// on file, so nothing was restored.
#[test]
fn db_create_on_a_fresh_directory_mints_and_says_nothing_about_a_restored_key() {
    let s = Scratch::new();
    let out = run(&s, &["db", "create", ESTATE, "--no-sensitive-tiers"]);
    assert_eq!(out.status.code(), Some(0), "db create must succeed:\n{}", stderr_of(&out));
    assert!(s.key_path().is_file(), "setup check: the fresh create minted db.key");
    assert_eq!(backup_records(&s), 1, "setup check: the minted key's record was written");
    assert!(
        !stderr_of(&out).contains(RESTORED_NOTICE),
        "a minted key is not reported as restored:\n{}",
        stderr_of(&out)
    );
}
