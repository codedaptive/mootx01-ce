// The backup record at start: one in the way stops the start, a good one is written for a
// good key, and an absent key file is recreated from it.

use std::path::Path;

use moot_mgr::resident_host::ResidentHost;

use super::support::{backup_folder, cfg, only_record, scratch, NOW};
use crate::common;

/// R-36 (MOOT_MGR_SPEC §12, Start order) with a backup record in the way: no key file, and the place where this
/// directory's record belongs holds a directory, not a record. The load is
/// unrecoverable and the key path is absent, so the start calls the create. The
/// create refuses, because it never overwrites a record. The start stops with
/// the load's fix-it text, not the create's refusal: that text says no new key
/// will be made, and it names the record. No key file is made, and the directory
/// at the record place is left as found (K-2 (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1)).
#[test]
fn start_with_no_key_and_an_unusable_backup_record_creates_nothing() {
    let dir = scratch("badrec");
    let config = cfg(&dir, "badrec");
    common::seed_install_key(&config);
    let key_path = persistence_kit::install_key_path(Path::new(&config.estates_directory));
    let record = only_record(&backup_folder(&config));
    std::fs::remove_file(&key_path).unwrap();
    std::fs::remove_file(&record).unwrap();
    std::fs::create_dir(&record).unwrap();

    let mut host = ResidentHost::new(config.clone(), NOW);
    let err = host.start().expect_err("a backup record in the way must stop the start");
    let msg = format!("{err:?}");
    assert!(msg.contains("will not make a new key"), "fix-it text expected: {msg}");
    assert!(
        msg.contains(&record.display().to_string()),
        "the fix-it text must name the backup record: {msg}"
    );
    assert_eq!(
        std::fs::symlink_metadata(&key_path).err().map(|e| e.kind()),
        Some(std::io::ErrorKind::NotFound),
        "no key file may be created while a record is in the way"
    );
    assert!(
        std::fs::symlink_metadata(&record).unwrap().file_type().is_dir(),
        "the directory at the record place is left as found (K-2)"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// R-36 (MOOT_MGR_SPEC §12, Start order) with a corrupt file in the way: no key file, and the place where this
/// directory's record belongs holds a 5-byte regular file that is not a record.
/// The load cannot use it, so the load is unrecoverable and the key path is
/// absent, so the start calls the create. The create refuses, because it never
/// overwrites an entry at the record name. The start stops with the load's
/// fix-it text. No key file is made, and the file at the record place keeps its
/// bytes (K-2 (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1)).
#[test]
fn start_with_no_key_and_a_corrupt_backup_record_file_creates_nothing() {
    let dir = scratch("corruptrec");
    let config = cfg(&dir, "corruptrec");
    common::seed_install_key(&config);
    let key_path = persistence_kit::install_key_path(Path::new(&config.estates_directory));
    let record = only_record(&backup_folder(&config));
    std::fs::remove_file(&key_path).unwrap();
    std::fs::write(&record, b"junk!").unwrap();

    let mut host = ResidentHost::new(config.clone(), NOW);
    let err = host.start().expect_err("a corrupt backup record must stop the start");
    let msg = format!("{err:?}");
    assert!(msg.contains("will not make a new key"), "fix-it text expected: {msg}");
    assert_eq!(
        std::fs::symlink_metadata(&key_path).err().map(|e| e.kind()),
        Some(std::io::ErrorKind::NotFound),
        "no key file may be created while a record is in the way"
    );
    assert_eq!(
        std::fs::read(&record).unwrap(),
        b"junk!",
        "the corrupt record file is left with its bytes (K-2)"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A good key starts the host, is left byte-identical, and gets its backup
/// record written (K-5 (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1)).
#[test]
fn start_with_a_key_loads_it_unchanged_and_backs_it_up() {
    let dir = scratch("good");
    let config = cfg(&dir, "good");
    common::seed_install_key(&config);
    let key_path = persistence_kit::install_key_path(Path::new(&config.estates_directory));
    let before = std::fs::read(&key_path).unwrap();
    assert_eq!(before.len(), 32);

    let mut host = ResidentHost::new(config.clone(), NOW);
    host.start().expect("a good key must start the host");
    host.stop();

    assert_eq!(std::fs::read(&key_path).unwrap(), before, "the key is never regenerated (K-1)");
    let records = std::fs::read_dir(backup_folder(&config))
        .expect("a good load makes the backup folder")
        .count();
    assert_eq!(records, 1, "one backup record per key directory");
    let _ = std::fs::remove_dir_all(&dir);
}

/// K-6 (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1): an ABSENT key file with a good backup is recreated from it (writing an
/// absent path is allowed) and the host starts on the readable file.
#[test]
fn start_recreates_an_absent_key_file_from_the_backup() {
    let dir = scratch("recreate");
    let config = cfg(&dir, "recreate");
    common::seed_install_key(&config);
    let key_path = persistence_kit::install_key_path(Path::new(&config.estates_directory));
    let original = std::fs::read(&key_path).unwrap();
    std::fs::remove_file(&key_path).unwrap();

    let mut host = ResidentHost::new(config.clone(), NOW);
    host.start().expect("a good backup recreates the absent key file");
    host.stop();
    assert_eq!(std::fs::read(&key_path).unwrap(), original, "same key, from the backup");
    let _ = std::fs::remove_dir_all(&dir);
}

