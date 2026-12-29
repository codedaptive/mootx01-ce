// codechi:test rit
use super::*;

/// Each restore outcome maps to its own line, and a key that was read
/// from `db.key` or minted maps to none.
#[test]
fn key_restored_notice_maps_each_restore_outcome_to_its_own_line() {
    assert_eq!(
        key_restored_notice(KeyOrigin::Loaded(InstallKeySource::RecreatedFromBackup)),
        Some(RESTORED_NOTICE),
        "a missing db.key recreated from the backup prints the restored line"
    );
    assert_eq!(
        key_restored_notice(KeyOrigin::Loaded(InstallKeySource::RestoredFromBackup)),
        Some(UNUSABLE_NOTICE),
        "an unusable db.key repaired from the backup prints the replacement line"
    );
    assert_eq!(key_restored_notice(KeyOrigin::Loaded(InstallKeySource::KeyFile)), None);
    assert_eq!(key_restored_notice(KeyOrigin::Minted), None);
}

/// A create that restores the estate key from a backup record already
/// on file restores that key and reports it. The report is the fixed notice,
/// written once to the notices writer.
#[test]
fn create_with_a_surviving_backup_says_the_key_was_restored() {
    let s = configuration("create-says-restored");
    let planted = plant_backup_record_for_work(&s);
    set_both_tiers(&s.dir);
    let mut notices = Vec::new();
    create("work", false, 0, &s.dir, || Ok(s.backup()), TierEntry::NotTerminal, &mut notices).unwrap();
    assert_eq!(
        String::from_utf8(notices).unwrap(),
        RESTORED_NOTICE,
        "a restored key is reported on its own line"
    );
    assert_eq!(
        std::fs::read(s.dir.join("databases").join("work").join(INSTALL_KEY_FILE)).unwrap(),
        planted,
        "the restored key is the planted one"
    );
}

/// A key minted for a fresh estate directory is not a
/// restored key, so `create` writes nothing to its notices writer.
#[test]
fn create_on_a_fresh_directory_says_nothing_about_a_restored_key() {
    let s = configuration("create-fresh-silent");
    set_both_tiers(&s.dir);
    let mut notices = Vec::new();
    create("work", false, 0, &s.dir, || Ok(s.backup()), TierEntry::NotTerminal, &mut notices).unwrap();
    assert!(
        notices.is_empty(),
        "a minted key is not reported as restored: {}",
        String::from_utf8_lossy(&notices)
    );
    assert_eq!(backup_entries(&s), 1, "setup check: the key was minted and its record written");
}

/// A plaintext create provides no key, so a backup record on
/// file for its path is neither read nor reported.
#[test]
fn create_no_encrypt_with_a_surviving_backup_says_nothing() {
    let s = configuration("create-plaintext-silent");
    plant_backup_record_for_work(&s);
    set_both_tiers(&s.dir);
    let mut notices = Vec::new();
    create("work", true, 0, &s.dir, || Ok(s.backup()), TierEntry::NotTerminal, &mut notices).unwrap();
    assert!(
        notices.is_empty(),
        "no key is restored for a plaintext create: {}",
        String::from_utf8_lossy(&notices)
    );
    assert_eq!(backup_entries(&s), 1, "the plaintext create leaves the backup record alone");
}
