// R-36 and K-1 on the memberwise config: the first start creates the key, a second loads it.

use std::path::Path;

use moot_mgr::resident_host::ResidentHost;

use super::support::{assert_backup_holds, backup_folder, cfg, only_record, scratch, NOW};

/// R-36 (MOOT_MGR_SPEC §12, Start order) on the memberwise config, whose posture is encrypted: a start over an
/// estates directory with no key creates the first key and its backup record, then serves. This is the
/// memberwise twin of `fresh_home_serve_creates_the_install_key_and_serves`.
#[test]
fn start_without_a_key_creates_it_and_serves() {
    let dir = scratch("absent");
    let config = cfg(&dir, "absent");
    let key_path = persistence_kit::install_key_path(Path::new(&config.estates_directory));
    assert!(!key_path.exists(), "the scratch directory starts with no key");

    let mut host = ResidentHost::new(config.clone(), NOW);
    host.start().expect("no key: the first start creates it and serves (R-36)");
    host.stop();

    let key_meta = std::fs::symlink_metadata(&key_path).expect("the first start wrote the key");
    assert!(key_meta.file_type().is_file(), "the key must be a regular file");
    let key = std::fs::read(&key_path).unwrap();
    assert_eq!(key.len(), 32, "the install key is 32 bytes");
    assert_backup_holds(&backup_folder(&config), &key);
    let _ = std::fs::remove_dir_all(&dir);
}

/// K-1 (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1) across starts: the first start creates the key, and a second start over
/// the same directory loads it. The second start creates nothing, so the key
/// bytes and the one backup record are unchanged.
#[test]
fn second_start_loads_the_key_and_creates_nothing() {
    let dir = scratch("second");
    let config = cfg(&dir, "second");
    let key_path = persistence_kit::install_key_path(Path::new(&config.estates_directory));
    let backup = backup_folder(&config);

    let mut first = ResidentHost::new(config.clone(), NOW);
    first.start().expect("the first start creates the key and serves");
    first.stop();
    let key = std::fs::read(&key_path).expect("the first start wrote the key");
    assert_eq!(key.len(), 32, "the install key is 32 bytes");
    let record = only_record(&backup);
    let record_bytes = std::fs::read(&record).unwrap();

    let mut second = ResidentHost::new(config.clone(), NOW);
    second.start().expect("the second start loads the key and serves");
    second.stop();

    assert_eq!(
        std::fs::read(&key_path).unwrap(),
        key,
        "the second start loads the key and never regenerates it (K-1)"
    );
    assert_eq!(only_record(&backup), record, "still one backup record, at the same name");
    assert_eq!(
        std::fs::read(&record).unwrap(),
        record_bytes,
        "the backup record is not rewritten"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

