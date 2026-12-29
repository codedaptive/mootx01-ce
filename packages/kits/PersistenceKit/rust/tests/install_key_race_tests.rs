// codechi:test rit
use crate::common::ScratchDir;
use persistence_kit::{ensure_install_key, InstallKeyBackup, StorageError};
use std::sync::{Arc, Barrier};

const STARTERS: usize = 8;
const ROUNDS: usize = 25;
const RECORD_APPEARED: &str = "a backup record appeared";

#[test]
fn concurrent_starters_all_get_the_one_key_on_disk() {
    let mut record_appeared = 0;
    for round in 0..ROUNDS {
        let scratch = ScratchDir::new("ik_race");
        let dir = Arc::new(scratch.path().join("estates"));
        let backup_folder = scratch.path().join("backup");
        #[cfg(unix)]
        if round % 2 == 1 {
            use std::os::unix::fs::DirBuilderExt as _;
            std::fs::DirBuilder::new().mode(0o700).create(&backup_folder).expect("create backup folder");
        }
        let backup = Arc::new(InstallKeyBackup::Directory(backup_folder));
        let barrier = Arc::new(Barrier::new(STARTERS));
        let handles: Vec<_> = (0..STARTERS)
            .map(|_| {
                let dir = Arc::clone(&dir);
                let barrier = Arc::clone(&barrier);
                let backup = Arc::clone(&backup);
                std::thread::spawn(move || {
                    barrier.wait();
                    ensure_install_key(&dir, &backup)
                })
            })
            .collect();
        let results: Vec<_> = handles.into_iter().map(|h| h.join().expect("starter thread")).collect();
        let on_disk = std::fs::read(dir.join("db.key")).expect("db.key was written");
        assert_eq!(on_disk.len(), 32, "round {round}: db.key is 32 bytes");
        for result in results {
            match result {
                Ok(key) => assert_eq!(key, on_disk, "round {round}: every starter gets the key on disk"),
                Err(StorageError::BackendUnavailable { reason }) if reason.contains(RECORD_APPEARED) => {
                    record_appeared += 1
                }
                Err(e) => panic!("round {round}: a starter failed: {e:?}"),
            }
        }
    }
    eprintln!(
        "install_key_race: {record_appeared} of {} calls saw a backup record appeared",
        ROUNDS * STARTERS
    );
}
