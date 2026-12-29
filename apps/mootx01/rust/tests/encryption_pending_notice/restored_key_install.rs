// codechi:test rit

use super::install_run::{declare_default_stale_plaintext, replace_stale_declaration};
use super::notices::RESTORED_NOTICE;
use super::scratch::{backup_folder, backup_records, snapshot, Scratch};

/// The repair line `install` writes to stderr when an unusable `db.key` beside
/// the estate was replaced with the key from its backup record. It is distinct
/// from the missing-key `RESTORED_NOTICE` and is never written with it.
const UNUSABLE_KEY_NOTICE: &str = "db.key was unusable. It was replaced with the estate key from the key backup.";

#[test]
fn install_that_mints_the_key_says_nothing_about_a_restored_key() {
    let s = Scratch::new();
    declare_default_stale_plaintext(&s);
    let stderr = replace_stale_declaration(&s);
    assert!(s.default_key_path().is_file(), "setup check: the replacement minted db.key");
    assert_eq!(backup_records(&s), 1, "setup check: the minted key's record was written");
    assert!(
        !stderr.lines().any(|line| line == RESTORED_NOTICE),
        "a minted key is not reported as restored:\n{stderr}"
    );
}

#[test]
fn install_with_a_surviving_backup_says_the_key_was_restored() {
    let s = Scratch::new();
    declare_default_stale_plaintext(&s);
    replace_stale_declaration(&s);
    let minted = std::fs::read(s.default_key_path()).expect("setup: read the minted db.key");
    std::fs::remove_file(s.default_key_path()).expect("setup: remove db.key");
    declare_default_stale_plaintext(&s);
    assert_eq!(backup_records(&s), 1, "setup: only the backup record survives");

    let stderr = replace_stale_declaration(&s);
    assert!(
        stderr.lines().any(|line| line == RESTORED_NOTICE),
        "install names the restored key on stderr:\n{stderr}"
    );
    assert_eq!(
        std::fs::read(s.default_key_path()).expect("db.key is back"),
        minted,
        "the restored key is the one the record held"
    );
    assert_eq!(backup_records(&s), 1, "the restore writes no second backup record");
}

#[test]
fn install_with_an_unusable_key_beside_the_estate_restores_the_key() {
    let s = Scratch::new();
    declare_default_stale_plaintext(&s);
    replace_stale_declaration(&s);
    let saved = std::fs::read(s.default_key_path()).expect("setup: read the backed-up key");
    let records = snapshot(&backup_folder(&s));
    std::fs::write(s.default_key_path(), b"short").expect("setup: write an unusable db.key");
    declare_default_stale_plaintext(&s);
    assert_eq!(backup_records(&s), 1, "setup: only the backup record survives");

    let stderr = replace_stale_declaration(&s);
    let restored = std::fs::read(s.default_key_path()).expect("db.key was repaired");
    assert_eq!(restored.len(), 32, "the unusable db.key is replaced by a 32-byte key");
    assert_eq!(restored, saved, "db.key holds the original backed-up key");
    assert_eq!(
        std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(s.default_key_path()).unwrap().permissions()) & 0o777,
        0o600,
        "the repaired key is owner-only"
    );
    assert_eq!(snapshot(&backup_folder(&s)), records, "the backup record is unchanged");
    assert_eq!(
        stderr.lines().filter(|line| *line == UNUSABLE_KEY_NOTICE).count(),
        1,
        "install reports the repair exactly once on stderr:\n{stderr}"
    );
    assert!(
        !stderr.lines().any(|line| line == RESTORED_NOTICE),
        "install does not print the missing-key restored line for an unusable db.key:\n{stderr}"
    );
    assert_eq!(backup_records(&s), 1, "the repair writes no second backup record");
}

#[test]
fn install_with_a_key_already_beside_the_estate_says_nothing() {
    let s = Scratch::new();
    declare_default_stale_plaintext(&s);
    replace_stale_declaration(&s);
    assert!(s.default_key_path().is_file(), "setup: db.key is beside the estate");
    declare_default_stale_plaintext(&s);

    let stderr = replace_stale_declaration(&s);
    assert!(s.default_key_path().is_file(), "the key on disk is left in place");
    assert!(
        !stderr.lines().any(|line| line == RESTORED_NOTICE),
        "a key already on disk is not reported as restored:\n{stderr}"
    );
}
