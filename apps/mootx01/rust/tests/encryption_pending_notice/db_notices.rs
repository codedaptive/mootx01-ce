// codechi:test rit

use super::estate_setup::{encrypted_estate, plaintext_estate, plaintext_with_key_and_no_manifest, KEY_BYTES};
use super::notices::NOTICE;
use super::scratch::{
    backup_folder, backup_records, run, snapshot, stderr_of, stdout_of, Scratch, ESTATE, ESTATE_DATABASE,
};

#[test]
fn db_list_names_a_pending_estate_under_its_row() {
    let s = Scratch::new();
    plaintext_with_key_and_no_manifest(&s);
    let out = run(&s, &["db", "list"]);
    assert_eq!(out.status.code(), Some(0), "db list must succeed:\n{}", stderr_of(&out));
    let stdout = stdout_of(&out);
    let lines: Vec<&str> = stdout.lines().collect();
    let row = lines
        .iter()
        .position(|line| line.starts_with("  work"))
        .unwrap_or_else(|| panic!("db list names the estate row:\n{stdout}"));
    assert_eq!(
        lines.get(row + 1).copied(),
        Some(format!("    {NOTICE}").as_str()),
        "the notice is the line under the estate's row:\n{stdout}"
    );
}

/// (2) With no key beside the plaintext estate, `db list` names nothing.
#[test]
fn db_list_without_a_key_names_nothing() {
    let s = Scratch::new();
    plaintext_estate(&s, false);
    let out = run(&s, &["db", "list"]);
    assert_eq!(out.status.code(), Some(0), "db list must succeed:\n{}", stderr_of(&out));
    assert!(!stdout_of(&out).contains(NOTICE), "no key, no notice:\n{}", stdout_of(&out));
}

#[test]
fn db_open_names_a_pending_estate_after_activating_it() {
    let s = Scratch::new();
    plaintext_with_key_and_no_manifest(&s);
    let out = run(&s, &["db", "open", ESTATE]);
    assert_eq!(out.status.code(), Some(0), "db open must succeed:\n{}", stderr_of(&out));
    assert_eq!(
        stdout_of(&out).lines().collect::<Vec<_>>(),
        vec!["Active estate set to 'work'.", NOTICE],
        "activation first, then the bare notice"
    );
}

/// (4) With no key, `db open` prints only the activation line.
#[test]
fn db_open_without_a_key_names_nothing() {
    let s = Scratch::new();
    plaintext_estate(&s, false);
    let out = run(&s, &["db", "open", ESTATE]);
    assert_eq!(out.status.code(), Some(0), "db open must succeed:\n{}", stderr_of(&out));
    assert_eq!(stdout_of(&out).lines().collect::<Vec<_>>(), vec!["Active estate set to 'work'."]);
}

#[test]
fn db_list_names_the_pending_estate_and_writes_nothing() {
    let s = Scratch::new();
    plaintext_with_key_and_no_manifest(&s);
    let before = snapshot(&s.root);
    let out = run(&s, &["db", "list"]);
    let after = snapshot(&s.root);
    assert_eq!(out.status.code(), Some(0), "db list must succeed:\n{}", stderr_of(&out));
    assert!(
        stdout_of(&out).lines().any(|line| line == format!("    {NOTICE}")),
        "db list names the pending estate:\n{}",
        stdout_of(&out)
    );
    assert_eq!(
        after, before,
        "db list must not create, mint, load or back up anything; the scratch tree changed"
    );
    assert_eq!(
        std::fs::read(s.key_path()).expect("db.key still exists"),
        KEY_BYTES.to_vec(),
        "db.key is byte-identical after db list"
    );
    assert!(
        !s.home.join(".mootx01-key-backup").exists(),
        "db list creates no install-key backup location"
    );
}

/// (10) A registered encrypted estate whose database, key and backup record are
/// all gone is not a plaintext file, so `db list` never resolves it: no key is
/// minted, no backup record is written and no notice is printed. Resolving an
/// absent file would mint a key, so the plaintext guard in
/// `encryption_pending_notice` (`commands/db/encryption_pending_notice.rs`) is what keeps this run read-only.
#[test]
fn db_list_on_a_missing_encrypted_estate_resolves_nothing() {
    let s = Scratch::new();
    encrypted_estate(&s);
    assert_eq!(backup_records(&s), 1, "setup: the encrypted create wrote one backup record");
    std::fs::remove_file(s.estate_dir().join(ESTATE_DATABASE)).expect("setup: remove estate.sqlite");
    std::fs::remove_file(s.key_path()).expect("setup: remove db.key");
    for record in std::fs::read_dir(backup_folder(&s)).expect("setup: read the backup folder") {
        let path = record.expect("setup: read a backup folder entry").path();
        std::fs::remove_file(path).expect("setup: remove the backup record");
    }
    assert_eq!(backup_records(&s), 0, "setup: the backup record is gone");

    let before = snapshot(&s.root);
    let out = run(&s, &["db", "list"]);
    let after = snapshot(&s.root);
    assert_eq!(out.status.code(), Some(0), "db list must succeed:\n{}", stderr_of(&out));
    assert!(
        !stdout_of(&out).contains(NOTICE),
        "a missing estate names no notice:\n{}",
        stdout_of(&out)
    );
    assert_eq!(
        after, before,
        "db list must not mint, restore or back up anything; the scratch tree changed"
    );
    assert!(!s.key_path().exists(), "no db.key is created for a missing estate");
    assert_eq!(backup_records(&s), 0, "no backup record is created for a missing estate");
}
