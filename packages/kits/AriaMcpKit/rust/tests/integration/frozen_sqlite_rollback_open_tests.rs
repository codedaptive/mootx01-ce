// codechi:test zit
//! MOOTX01_FROZEN, HOME and XDG are process-global, so this test reexecutes.

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use persistence_kit::{EstateEncryptionConfig, InstallKeyBackup};
use rusqlite::OpenFlags;
use std::fs;
use std::path::Path;

use crate::scratch::ScratchDir;

#[test]
fn frozen_sqlite_rollback_open_keeps_bytes() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("frozen-rollback-open");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    std::env::set_var("HOME", scratch.path());
    std::env::set_var("XDG_DATA_HOME", scratch.join("data"));
    std::env::set_var("XDG_CONFIG_HOME", scratch.join("config"));
    std::env::set_var("XDG_CACHE_HOME", scratch.join("cache"));

    let mut failures = 0;
    for row in ["rollback", "no-identity", "missing-key"] {
        let result = std::panic::catch_unwind(|| {
            std::env::remove_var(EstatePosture::ENVIRONMENT_KEY);
            let dir = scratch.join(row);
            fs::create_dir_all(&dir).expect("create estate directory");
            let path = dir.join("estate.sqlite");
            let path_text = path.to_str().expect("UTF-8 scratch path");
            let key = dir.join("db.key");
            if row == "missing-key" {
                let backup_dir = scratch.join("key-backup");
                let backup = InstallKeyBackup::Directory(backup_dir.clone());
                persistence_kit::ensure_install_key(&dir, &backup).expect("create install key");
                let live = EstateRegistry::new_sqlite_with(
                    path_text, "test-owner",
                    EstateOpening { install_key_backup: Some(backup), ..EstateOpening::REGISTERED },
                    EstateEncryptionConfig::plaintext(),
                ).expect("create encrypted estate");
                drop(live);
                fs::remove_file(&key).expect("remove install key");
                fs::remove_dir_all(backup_dir).expect("remove key backup");
            } else {
                drop(EstateRegistry::new_sqlite(path_text, "test-owner").expect("create live estate"));
                let conn = persistence_kit::sqlite_open_v2(&path, OpenFlags::SQLITE_OPEN_READ_WRITE)
                    .expect("initialize SQLite").expect("open estate");
                if row == "no-identity" {
                    assert_eq!(conn.execute("DELETE FROM manifest WHERE key = 'estate_uuid'", []).unwrap(), 1);
                }
                conn.execute_batch("PRAGMA journal_mode=DELETE;").expect("set rollback journal");
                conn.close().expect("close SQLite");
            }
            let before = fs::read(&path).expect("read estate before frozen open");
            let wal = format!("{path_text}-wal");
            let shm = format!("{path_text}-shm");
            let names = || {
                let mut entries: Vec<_> = fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().file_name()).collect();
                entries.sort();
                entries
            };
            let listing_before = names();
            if row != "missing-key" {
                assert_eq!(&before[18..20], &[1, 1], "{row}: rollback header precondition");
                assert!(!Path::new(&wal).exists() && !Path::new(&shm).exists(), "{row}: no WAL siblings initially");
            } else {
                assert!(!before.starts_with(b"SQLite format 3\0"), "encrypted fixture must not have a plaintext header");
                assert!(!key.exists(), "key must be absent before frozen open");
            }

            std::env::set_var(EstatePosture::ENVIRONMENT_KEY, "1");
            let opened = EstateRegistry::new_sqlite(path_text, "test-owner");
            let mut row_failures = 0;
            if row == "rollback" {
                let did_open = opened.is_ok();
                drop(opened);
                row_failures += usize::from(std::panic::catch_unwind(|| {
                    assert!(did_open, "{row}: frozen open must succeed");
                }).is_err());
                let after = fs::read(&path).expect("read estate after frozen open");
                row_failures += usize::from(std::panic::catch_unwind(|| {
                    assert_eq!(&after[18..20], &[1, 1], "{row}: rollback header");
                }).is_err());
                row_failures += usize::from(std::panic::catch_unwind(|| {
                    assert!(!Path::new(&wal).exists(), "{row}: WAL must be absent");
                    assert!(!Path::new(&shm).exists(), "{row}: SHM must be absent");
                }).is_err());
                row_failures += usize::from(std::panic::catch_unwind(|| {
                    assert_eq!(names(), listing_before, "{row}: directory listing");
                }).is_err());
            } else {
                let refusal = opened.err();
                let token = if row == "no-identity" { "frozen estate has no persisted identity" } else { "db.key" };
                row_failures += usize::from(std::panic::catch_unwind(|| {
                    assert!(refusal.as_deref().is_some_and(|error| error.contains(token)), "{row}: refusal {refusal:?}");
                }).is_err());
                if row == "missing-key" {
                    row_failures += usize::from(std::panic::catch_unwind(|| {
                        assert!(!key.exists(), "{row}: key must remain absent");
                    }).is_err());
                }
            }
            row_failures += usize::from(std::panic::catch_unwind(|| {
                assert!(fs::read(&path).unwrap() == before, "{row}: main bytes changed");
            }).is_err());
            assert_eq!(row_failures, 0, "{row}: assertions failed");
        });
        failures += usize::from(result.is_err());
    }
    assert_eq!(failures, 0, "frozen SQLite rows failed");
}
