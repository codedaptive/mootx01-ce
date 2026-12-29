// codechi:test rit
use std::cell::Cell;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::rc::Rc;

use persistence_kit::InstallKeyBackup;
use super::backup_paths;

#[test]
fn missing_backup_folder_has_no_paths() {
    let backup = InstallKeyBackup::Directory(PathBuf::from("/missing"));
    let mut calls = Vec::new();
    let result = backup_paths(&backup, &mut |folder| {
        calls.push(folder.to_path_buf());
        Err(io::Error::new(ErrorKind::NotFound, "missing"))
    });
    assert_eq!(result.unwrap(), Vec::<PathBuf>::new());
    assert_eq!(calls, vec![PathBuf::from("/missing")]);
}

#[test]
fn backup_folder_precedes_sorted_regular_files_and_excludes_other_entries() {
    let backup = InstallKeyBackup::Directory(PathBuf::from("/backup"));
    let mut calls = Vec::new();
    let result = backup_paths(&backup, &mut |folder| {
        calls.push(folder.to_path_buf());
        Ok(Box::new(vec![
            Ok((PathBuf::from("/backup/b.rec"), true)),
            Ok((PathBuf::from("/backup/sub"), false)),
            Ok((PathBuf::from("/backup/l"), false)),
            Ok((PathBuf::from("/backup/a.rec"), true)),
        ].into_iter()))
    });
    assert_eq!(result.unwrap(), vec![PathBuf::from("/backup"), PathBuf::from("/backup/a.rec"), PathBuf::from("/backup/b.rec")]);
    assert_eq!(calls, vec![PathBuf::from("/backup")]);
}

#[test]
fn empty_existing_backup_folder_is_the_only_path() {
    let backup = InstallKeyBackup::Directory(PathBuf::from("/backup"));
    let result = backup_paths(&backup, &mut |_| Ok(Box::new(std::iter::empty())));
    assert_eq!(result.unwrap(), vec![PathBuf::from("/backup")]);
}

#[test]
fn backup_folder_read_error_names_the_folder() {
    let backup = InstallKeyBackup::Directory(PathBuf::from("/not-a-folder"));
    let result = backup_paths(&backup, &mut |_| Err(io::Error::new(ErrorKind::PermissionDenied, "read denied")));
    let failure = result.unwrap_err();
    assert_eq!(failure.path, PathBuf::from("/not-a-folder"));
    assert_eq!(failure.source.kind(), ErrorKind::PermissionDenied);
    assert_eq!(failure.source.to_string(), "read denied");
}

#[test]
fn endless_listing_is_refused_after_exactly_1025_pulls() {
    let backup = InstallKeyBackup::Directory(PathBuf::from("/backup"));
    let pulls = Rc::new(Cell::new(0));
    let result = backup_paths(&backup, &mut |_| {
        let pulls = Rc::clone(&pulls);
        Ok(Box::new(std::iter::repeat_with(move || {
            pulls.set(pulls.get() + 1);
            Ok((PathBuf::from("/backup/entry"), false))
        })))
    });
    let failure = result.unwrap_err();
    assert_eq!(failure.path, PathBuf::from("/backup"));
    assert_eq!(failure.source.kind(), ErrorKind::Other);
    assert_eq!(failure.source.to_string(), "install key backup folder holds more than 1024 entries");
    assert_eq!(failure.to_string(), "/backup: install key backup folder holds more than 1024 entries");
    assert_eq!(pulls.get(), 1025);
}

#[test]
fn exactly_1024_regular_files_pass_sorted_after_the_folder() {
    let backup = InstallKeyBackup::Directory(PathBuf::from("/backup"));
    let result = backup_paths(&backup, &mut |_| Ok(Box::new(
        (0..1024).rev().map(|n| Ok((PathBuf::from(format!("/backup/{n:04}.rec")), true)))
    )));
    let mut expected = vec![PathBuf::from("/backup")];
    expected.extend((0..1024).map(|n| PathBuf::from(format!("/backup/{n:04}.rec"))));
    assert_eq!(result.unwrap(), expected);
}

#[test]
fn iterator_entry_error_names_the_folder() {
    let backup = InstallKeyBackup::Directory(PathBuf::from("/backup"));
    let result = backup_paths(&backup, &mut |_| Ok(Box::new(vec![
        Ok((PathBuf::from("/backup/first"), true)),
        Err(io::Error::new(ErrorKind::PermissionDenied, "entry denied")),
    ].into_iter())));
    let failure = result.unwrap_err();
    assert_eq!(failure.path, PathBuf::from("/backup"));
    assert_eq!(failure.source.kind(), ErrorKind::PermissionDenied);
    assert_eq!(failure.source.to_string(), "entry denied");
}
