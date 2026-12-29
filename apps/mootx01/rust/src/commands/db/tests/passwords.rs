// codechi:test rit
use super::*;

#[test]
fn delete_without_a_secret_password_refuses_and_names_set_password() {
    let s = configuration("delete-unset");
    make(&s, "work", true, 0).unwrap();
    let dir = s.dir.join("databases").join("work");
    let err = delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, never, || panic!("no confirmation before auth"), &mut io::sink(), &mut io::sink()).unwrap_err();
    assert!(err.contains("mootx01 db set-password secret"), "{err}");
    assert!(dir.exists(), "refused delete touches nothing");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some());
}

#[test]
fn delete_with_a_wrong_password_refuses_even_with_yes() {
    let s = configuration("delete-wrong");
    make(&s, "work", true, 0).unwrap();
    set_secret(&s.dir, "owner");
    let dir = s.dir.join("databases").join("work");
    for yes in [false, true] {
        let err = delete("work", yes, &s.dir, &s.backup(), &s.identity_folder(), 0, answer("guess"), || panic!("no confirmation before auth"), &mut io::sink(), &mut io::sink())
            .unwrap_err();
        assert!(err.contains("incorrect secret-tier password"), "{err}");
        assert!(dir.exists(), "refused delete touches nothing (yes={yes})");
    }
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some());
}

#[test]
fn delete_refuses_a_corrupt_password_file() {
    let s = configuration("delete-corrupt");
    make(&s, "work", true, 0).unwrap();
    std::fs::write(sensitivity_hashes::hashes_path(&s.dir), b"{\"version\":1,\"secret_salt\":\"00\"}").unwrap();
    let err = delete("work", true, &s.dir, &s.backup(), &s.identity_folder(), 0, never, || true, &mut io::sink(), &mut io::sink()).unwrap_err();
    assert!(err.contains("corrupt"), "{err}");
    assert!(s.dir.join("databases").join("work").exists());
}

#[test]
fn set_password_sets_one_tier_and_preserves_the_other() {
    let s = scratch_directory("set-password");
    let mut answers = script(&["first", "first"]);
    set_password(SensitivityTier::Restricted, &s.dir, &mut reader(&mut answers)).unwrap();
    assert!(answers.is_empty(), "an unset tier asks only for the new password, twice");
    assert!(verifies(&s.dir, SensitivityTier::Restricted, "first"));
    assert!(sensitivity_hashes::load(&s.dir).unwrap().secret.is_none(), "secret stays sealed");

    let mut answers = script(&["vault", "vault"]);
    set_password(SensitivityTier::Secret, &s.dir, &mut reader(&mut answers)).unwrap();
    assert!(verifies(&s.dir, SensitivityTier::Secret, "vault"));
    assert!(verifies(&s.dir, SensitivityTier::Restricted, "first"), "restricted preserved");
}

#[test]
fn set_password_requires_the_current_password_to_change() {
    let s = scratch_directory("set-password-change");
    set_secret(&s.dir, "old");
    let mut answers = script(&["wrong", "new", "new"]);
    let err = set_password(SensitivityTier::Secret, &s.dir, &mut reader(&mut answers)).unwrap_err();
    assert!(err.contains("incorrect current secret-tier password"), "{err}");
    assert!(verifies(&s.dir, SensitivityTier::Secret, "old"), "unchanged");

    let mut answers = script(&["old", "new", "new"]);
    set_password(SensitivityTier::Secret, &s.dir, &mut reader(&mut answers)).unwrap();
    assert!(verifies(&s.dir, SensitivityTier::Secret, "new"));
    assert!(!verifies(&s.dir, SensitivityTier::Secret, "old"));
}

#[test]
fn set_password_refuses_a_mismatch_or_an_empty_entry() {
    let s = scratch_directory("set-password-mismatch");
    let mut answers = script(&["one", "two"]);
    let err = set_password(SensitivityTier::Secret, &s.dir, &mut reader(&mut answers)).unwrap_err();
    assert!(err.contains("did not match"), "{err}");
    let mut answers = script(&[""]);
    let err = set_password(SensitivityTier::Secret, &s.dir, &mut reader(&mut answers)).unwrap_err();
    assert!(err.contains("must not be empty"), "{err}");
    assert!(!sensitivity_hashes::hashes_path(&s.dir).exists(), "nothing written");
}

#[test]
fn set_password_refuses_a_corrupt_file_and_leaves_it() {
    let s = scratch_directory("set-password-corrupt");
    let path = sensitivity_hashes::hashes_path(&s.dir);
    std::fs::write(&path, b"not json").unwrap();
    let mut answers = script(&["new", "new"]);
    let err = set_password(SensitivityTier::Secret, &s.dir, &mut reader(&mut answers)).unwrap_err();
    assert!(err.contains("corrupt"), "{err}");
    assert_eq!(std::fs::read(&path).unwrap(), b"not json", "never overwritten");
    assert_eq!(answers.len(), 2, "refused before any prompt");
}

#[test]
fn create_with_no_sensitive_tiers_leaves_both_sealed() {
    let s = configuration("create-sealed");
    let mut notices = Vec::new();
    create("work", true, 0, &s.dir, || Ok(s.backup()), TierEntry::Sealed, &mut notices).unwrap();
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some());
    assert_eq!(sensitivity_hashes::load(&s.dir).unwrap(), SensitivityHashes::default());
    assert!(String::from_utf8(notices).unwrap().contains(SET_PASSWORD_HINT));
}

#[test]
fn create_on_a_terminal_sets_both_tier_passwords() {
    let s = configuration("create-prompt");
    let mut answers = script(&["r-pass", "r-pass", "s-pass", "s-pass"]);
    let mut notices = Vec::new();
    create("work", true, 0, &s.dir, || Ok(s.backup()), TierEntry::Prompt(&mut reader(&mut answers)), &mut notices).unwrap();
    assert!(answers.is_empty());
    assert!(verifies(&s.dir, SensitivityTier::Restricted, "r-pass"));
    assert!(verifies(&s.dir, SensitivityTier::Secret, "s-pass"));
    assert!(notices.is_empty(), "nothing left sealed, nothing to notice");

    // The passwords are the install's: a second create asks for nothing.
    create("other", true, 0, &s.dir, || Ok(s.backup()), TierEntry::Prompt(&mut never), &mut io::sink()).unwrap();
}

#[test]
fn create_on_a_terminal_refuses_a_mismatch_and_creates_nothing() {
    let s = configuration("create-mismatch");
    let mut answers = script(&["r-pass", "r-typo"]);
    let err = create("work", true, 0, &s.dir, || Ok(s.backup()), TierEntry::Prompt(&mut reader(&mut answers)), &mut io::sink())
        .unwrap_err();
    assert!(err.contains("did not match") && err.contains("nothing was created"), "{err}");
    assert!(!s.dir.join("databases").join("work").exists());
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none());
    assert!(!sensitivity_hashes::hashes_path(&s.dir).exists());
}

#[test]
fn create_off_a_terminal_creates_sealed_and_prints_the_notice() {
    let s = configuration("create-not-terminal");
    set_secret(&s.dir, "owner");
    let mut notices = Vec::new();
    create("work", true, 0, &s.dir, || Ok(s.backup()), TierEntry::NotTerminal, &mut notices).unwrap();
    assert!(EstateCatalog::open().unwrap().record_named("work").is_some());
    let notice = String::from_utf8(notices).unwrap();
    assert!(notice.contains("mootx01 db set-password restricted|secret"), "{notice}");
    assert!(notice.contains("restricted tier") && !notice.contains("secret tier"), "names only the unset tier: {notice}");
    let hashes = sensitivity_hashes::load(&s.dir).unwrap();
    assert!(hashes.restricted.is_none(), "unset tier stays sealed");
    assert!(verifies(&s.dir, SensitivityTier::Secret, "owner"), "set tier untouched");
}

#[test]
fn create_refuses_a_corrupt_password_file_unless_sealed() {
    let s = configuration("create-corrupt");
    std::fs::write(sensitivity_hashes::hashes_path(&s.dir), b"[]").unwrap();
    let err = create("work", true, 0, &s.dir, || Ok(s.backup()), TierEntry::Prompt(&mut never), &mut io::sink()).unwrap_err();
    assert!(err.contains("corrupt") && err.contains("--no-sensitive-tiers"), "{err}");
    assert!(!s.dir.join("databases").join("work").exists());
    create("work", true, 0, &s.dir, || Ok(s.backup()), TierEntry::Sealed, &mut io::sink()).unwrap();
    assert_eq!(std::fs::read(sensitivity_hashes::hashes_path(&s.dir)).unwrap(), b"[]");
}
