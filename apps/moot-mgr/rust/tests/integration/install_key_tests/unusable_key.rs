// K-2, K-3 and K-7: a key file that is short, unreadable, a link, or unusable beside a good
// backup stops the start and is left as found.

use std::path::Path;

use moot_mgr::resident_host::ResidentHost;

use super::support::{backup_folder, cfg, record_files, scratch, NOW};
use crate::common;

/// K-7 (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1): a key file that is present but has the wrong length, with no backup
/// record, is not replaced. The start refuses with the fix-it text, the file is
/// left as found, and no backup record is written.
#[test]
fn start_with_a_short_key_and_no_backup_refuses_and_writes_nothing() {
    let dir = scratch("short");
    let config = cfg(&dir, "short");
    let estates = Path::new(&config.estates_directory);
    std::fs::create_dir_all(estates).unwrap();
    let key_path = persistence_kit::install_key_path(estates);
    std::fs::write(&key_path, b"123456").unwrap();

    let mut host = ResidentHost::new(config.clone(), NOW);
    let err = host.start().expect_err("a short key with no backup must refuse the start");
    let msg = format!("{err:?}");
    assert!(msg.contains("will not make a new key"), "fix-it text expected: {msg}");
    assert_eq!(
        std::fs::read(&key_path).unwrap(),
        b"123456",
        "the unusable key file is left exactly as found (K-2)"
    );
    assert!(record_files(&backup_folder(&config)).is_empty(), "no backup record is written");
    let _ = std::fs::remove_dir_all(&dir);
}

/// K-7 (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1) for a key that exists but cannot be read: mode 000 with no backup
/// record. The start refuses with the fix-it text, the file keeps its bytes, and
/// no backup record is written. Skipped as root, because root reads a mode-000
/// file: the premise cannot be built there.
#[cfg(unix)]
#[test]
fn start_with_an_unreadable_key_and_no_backup_refuses_and_leaves_it() {
    use std::os::unix::fs::PermissionsExt as _;

    // SAFETY: geteuid takes no arguments and cannot fail.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("skipped: running as root, so mode 000 does not stop a read");
        return;
    }
    let dir = scratch("unread");
    let config = cfg(&dir, "unread");
    let estates = Path::new(&config.estates_directory);
    std::fs::create_dir_all(estates).unwrap();
    let key_path = persistence_kit::install_key_path(estates);
    std::fs::write(&key_path, [9u8; 32]).unwrap();
    std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o000)).unwrap();

    let mut host = ResidentHost::new(config.clone(), NOW);
    let err = host.start().expect_err("an unreadable key with no backup must refuse the start");
    let msg = format!("{err:?}");
    assert!(msg.contains("will not make a new key"), "fix-it text expected: {msg}");
    // The length is read from metadata, which needs no read permission on the
    // file. Read access is restored before the bytes are compared.
    assert_eq!(
        std::fs::metadata(&key_path).unwrap().len(),
        32,
        "the unreadable key file is left in place (K-2)"
    );
    std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(std::fs::read(&key_path).unwrap(), vec![9u8; 32], "the bytes are unchanged");
    assert!(record_files(&backup_folder(&config)).is_empty(), "no backup record is written");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A link at the key path is refused, left in place, and never followed or
/// replaced (K-2 (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1), K-3 (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1)).
#[cfg(unix)]
#[test]
fn start_refuses_a_link_at_the_key_path_and_leaves_it() {
    let dir = scratch("link");
    let config = cfg(&dir, "link");
    let estates = Path::new(&config.estates_directory);
    std::fs::create_dir_all(estates).unwrap();
    let target = Path::new(&dir).join("elsewhere.key");
    std::fs::write(&target, [7u8; 32]).unwrap();
    let key_path = estates.join("db.key");
    std::os::unix::fs::symlink(&target, &key_path).unwrap();

    let mut host = ResidentHost::new(config.clone(), NOW);
    let err = host.start().expect_err("a link at the key path must fail");
    assert!(format!("{err:?}").contains("symbolic link"), "{err:?}");
    assert!(std::fs::symlink_metadata(&key_path).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read(&target).unwrap(), vec![7u8; 32]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A wrong-length key file with a good backup does NOT start the host: the
/// estate openers read `db.key` themselves, so a host started from the backup
/// key could not open its estates (or would create them unencrypted). The
/// unusable file is left exactly as found (K-2 (docs/reference/ESTATEENCRYPTION_SPEC.md §8.1)).
#[test]
fn start_refuses_an_unusable_key_file_even_with_a_good_backup_and_leaves_the_file() {
    let dir = scratch("restore");
    let config = cfg(&dir, "restore");
    common::seed_install_key(&config);
    let key_path = persistence_kit::install_key_path(Path::new(&config.estates_directory));
    std::fs::write(&key_path, b"short").unwrap();

    let mut host = ResidentHost::new(config.clone(), NOW);
    let err = host.start().expect_err("an unusable key file must not start the host");
    assert!(format!("{err:?}").contains("cannot be read"), "{err:?}");
    assert_eq!(std::fs::read(&key_path).unwrap(), b"short", "the unreadable file is untouched");
    let _ = std::fs::remove_dir_all(&dir);
}

