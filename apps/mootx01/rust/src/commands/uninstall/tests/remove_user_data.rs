// codechi:test rit
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::commands::install::TrashPath;
use super::super::remove_user_data::trash_data_directory;
use super::support::*;

#[test]
fn uninstall_trashes_external_owned_files_and_preserves_unrelated_siblings() {
    let data = tmp_home("uninstall-trash");
    let data_path = data.to_path_buf();
    let external = tmp_home("uninstall-trash-external");
    let in_tree = data.join("databases/default/estate.sqlite");
    let external_db = external.join("work/estate.sqlite");
    let external_wal = external.join("work/estate.sqlite-wal");
    let sentinel = external.join("work/unrelated.txt");
    let absent_external_db = external.join("absent/estate.sqlite");
    for file in [&in_tree, &external_db, &external_wal, &sentinel] {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, b"x").unwrap();
    }

    let recorded = Arc::new(Mutex::new(Vec::<PathBuf>::new()));
    let recorder = Arc::clone(&recorded);
    let trash: TrashPath = Box::new(move |path: &Path| {
        recorder.lock().unwrap().push(path.to_path_buf());
        if path.is_dir() {
            std::fs::remove_dir_all(path)
        } else {
            std::fs::remove_file(path)
        }
        .map_err(|error| error.to_string())
    });
    let result = trash_data_directory(
        &data,
        &[
            in_tree,
            external_db.clone(),
            external_wal.clone(),
            external_db.clone(),
            absent_external_db,
        ],
        &trash,
    );

    assert!(result.is_ok(), "{result:?}");
    let recorded = recorded.lock().unwrap();
    assert_eq!(
        recorded.iter().cloned().collect::<HashSet<_>>(),
        [data_path.clone(), external_db.clone(), external_wal].into_iter().collect()
    );
    assert_eq!(recorded.last(), Some(&data_path));
    assert!(!data_path.exists());
    assert!(!external_db.exists());
    assert!(sentinel.exists());
    assert!(sentinel.parent().unwrap().exists());
}
