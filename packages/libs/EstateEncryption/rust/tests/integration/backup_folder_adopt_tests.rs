use crate::test_support::{assert_unavailable, Scratch};
use estate_encryption::ensure_backup_folder_with;
use std::cell::Cell;
use std::fs;
use std::io;
use std::path::Path;

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

#[cfg(unix)]
#[test]
fn backup_folder_adopt_uses_a_passing_folder_without_chmod() {
    let root = Scratch::new("backup-folder-adopt");
    let folder = root.path().join("backup");
    let result = ensure_backup_folder_with(&folder, |p| {
        fs::create_dir(p).unwrap();
        set_mode(p, 0o500);
        Err(io::Error::from(io::ErrorKind::AlreadyExists))
    });
    let mode = crate::test_support::mode(&folder);
    set_mode(&folder, 0o700);
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(mode, 0o500);
}

#[cfg(unix)]
#[test]
fn backup_folder_adopt_returns_the_checks_refusal() {
    type Plant = fn(&Path);
    type Check = fn(&Path, &str);
    let rows: [(&str, Plant, &str, Check); 2] = [
        (
            "mode 755",
            |p| {
                fs::create_dir(p).unwrap();
                set_mode(p, 0o755);
            },
            "the key backup folder has mode 755 and other users can reach it; run `chmod 700 {f}` \
             and start again",
            |p, name| assert_eq!(crate::test_support::mode(p), 0o755, "row {name}"),
        ),
        (
            "regular file",
            |p| fs::write(p, b"not a folder").unwrap(),
            "the key backup location is not a directory (links are not followed); move it aside, \
             or replace it with a folder only you can reach (`chmod 700 {f}`), and start again",
            |p, name| assert!(fs::symlink_metadata(p).unwrap().is_file(), "row {name}"),
        ),
    ];
    for (name, plant, detail, check) in rows {
        let root = Scratch::new("backup-folder-adopt-refuse");
        let folder = root.path().join("backup");
        let result = ensure_backup_folder_with(&folder, |p| {
            plant(p);
            Err(io::Error::from(io::ErrorKind::AlreadyExists))
        });
        let expected = detail.replace("{f}", &folder.display().to_string());
        assert_unavailable(result, &folder, &expected);
        check(&folder, name);
    }
}

#[test]
fn backup_folder_adopt_gone_again_returns_the_create_error() {
    let root = Scratch::new("backup-folder-adopt-gone");
    let folder = root.path().join("backup");
    let calls = Cell::new(0u32);
    let result = ensure_backup_folder_with(&folder, |_| {
        calls.set(calls.get() + 1);
        Err(io::Error::new(io::ErrorKind::AlreadyExists, "raced and gone"))
    });
    assert_unavailable(result, &folder, "create the key backup folder: raced and gone");
    assert_eq!(calls.get(), 1);
    assert!(fs::symlink_metadata(&folder).is_err(), "the folder must be absent");
}
