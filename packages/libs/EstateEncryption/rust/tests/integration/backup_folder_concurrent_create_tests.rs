use crate::test_support::Scratch;
use estate_encryption::{create_install_key, InstallKeyBackup};
use std::fs;
use std::sync::{Arc, Barrier};
use std::thread;

#[test]
fn backup_folder_concurrent_create_uses_the_first_starters_folder() {
    const THREADS: usize = 32;
    const ROUNDS: usize = 8;

    for round in 0..ROUNDS {
        let root = Scratch::new("backup-folder-concurrent-create");
        let folder = root.path().join("backup");
        let barrier = Arc::new(Barrier::new(THREADS));
        let keys: Vec<_> = (0..THREADS)
            .map(|i| {
                let path = root.path().join(format!("keys-{i}"));
                fs::create_dir(&path).unwrap();
                path
            })
            .collect();
        let handles: Vec<_> = keys
            .into_iter()
            .map(|keys| {
                let barrier = Arc::clone(&barrier);
                let backup = InstallKeyBackup::Directory(folder.clone());
                thread::spawn(move || {
                    barrier.wait();
                    create_install_key(&keys, &backup)
                })
            })
            .collect();
        let results: Vec<_> = handles.into_iter().map(|handle| handle.join().unwrap()).collect();
        assert!(results.iter().all(Result::is_ok), "round {round}: {results:?}");
        assert!(folder.is_dir(), "round {round}: backup is not a directory");
        #[cfg(unix)]
        assert_eq!(crate::test_support::mode(&folder), 0o700, "round {round}");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), THREADS, "round {round}");
    }
}
