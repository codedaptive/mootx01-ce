//! Contained reads refuse folder links according to their target text.

#![cfg(unix)]

use crate::common::TempPath;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use vault_kit::test_seams::read_contained_vault_file;
use vault_kit::VaultKitError;

fn check_folder_link(
    link: &str,
    target: impl FnOnce(&Path, &Path) -> PathBuf,
    read: &str,
    expected: &str,
) {
    let guard = TempPath::dir("vaultkit-folder-link-text");
    let vault = guard.path().join("vault");
    let outside = guard.path().join("outside");
    std::fs::create_dir_all(vault.join("real")).unwrap();
    std::fs::create_dir_all(vault.join("sub")).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(vault.join("real/note.md"), "inside").unwrap();
    std::fs::write(vault.join("note.md"), "inside").unwrap();
    std::fs::write(outside.join("note.md"), "OUTSIDE-SECRET").unwrap();
    symlink(&outside, vault.join("hop")).unwrap();
    symlink(target(&vault, &outside), vault.join(link)).unwrap();

    let result = read_contained_vault_file(&vault, read);
    assert!(matches!(&result, Err(VaultKitError::AdapterError(message))
        if message == expected), "{result:?}");
}

macro_rules! folder_link_rows {
    ($($name:ident => ($link:expr, $target:expr, $read:expr, $expected:expr),)*) => {
        $(#[test] fn $name() { check_folder_link($link, $target, $read, $expected); })*
    };
}

#[test]
fn combining_mark_target_leaving_the_vault_is_outside() {
    let cases = [
        ("relative parent", "../\u{301}x", false),
        ("link through sub", "sub/\u{301}x", true),
    ];
    let outcomes: Vec<_> = cases.iter().map(|&(name, target, through_sub)| {
        let guard = TempPath::dir("vaultkit-folder-link-combining");
        let vault = guard.path().join("vault");
        std::fs::create_dir(&vault).unwrap();
        let outside = if through_sub {
            let outside = guard.path().join("outside");
            std::fs::create_dir(&outside).unwrap();
            symlink(&outside, vault.join("sub")).unwrap();
            outside
        } else {
            guard.path().to_path_buf()
        };
        std::fs::create_dir(outside.join("\u{301}x")).unwrap();
        std::fs::write(outside.join("\u{301}x/note.md"), "OUTSIDE-SECRET").unwrap();
        symlink(target, vault.join("a")).unwrap();
        let result = read_contained_vault_file(&vault, "a/note.md");
        (name, match result {
            Err(VaultKitError::AdapterError(message)) => message,
            other => format!("{other:?}"),
        })
    }).collect();
    assert_eq!(outcomes, vec![
        ("relative parent", "vault export path resolves outside the vault root after symlink expansion".to_string()),
        ("link through sub", "vault export path resolves outside the vault root after symlink expansion".to_string()),
    ]);
}

folder_link_rows! {
    absolute_inside => ("link", |vault: &Path, _: &Path| vault.join("real"), "link/note.md",
        "path contains a folder link"),
    relative_inside_from_nested_folder => ("sub/link", |_: &Path, _: &Path| "../real".into(), "sub/link/note.md",
        "path contains a folder link"),
    absolute_inside_canonical_root => ("link", |vault: &Path, _: &Path| std::fs::canonicalize(vault).unwrap().join("real"), "link/note.md",
        "path contains a folder link"),
    link_to_vault_root => ("link", |_: &Path, _: &Path| ".".into(), "link/note.md",
        "path contains a folder link"),
    absolute_outside => ("link", |_: &Path, outside: &Path| outside.to_path_buf(), "link/note.md",
        "vault export path resolves outside the vault root after symlink expansion"),
    relative_outside => ("link", |_: &Path, _: &Path| "../outside".into(), "link/note.md",
        "vault export path resolves outside the vault root after symlink expansion"),
    target_crosses_another_link => ("link", |_: &Path, _: &Path| "hop".into(), "link/note.md",
        "vault export path resolves outside the vault root after symlink expansion"),
    dangling_inside => ("link", |_: &Path, _: &Path| "missing".into(), "link/note.md",
        "vault export path resolves outside the vault root after symlink expansion"),
    non_utf8_target => ("link", |vault: &Path, _: &Path| {
        std::fs::create_dir(vault.join("real\u{FFFD}")).unwrap();
        std::fs::write(vault.join("real\u{FFFD}/note.md"), "inside").unwrap();
        OsStr::from_bytes(b"real\xff").into()
    }, "link/note.md", "vault export path resolves outside the vault root after symlink expansion"),
    byte_order_mark_target => ("link", |_: &Path, _: &Path| "\u{FEFF}real".into(), "link/note.md",
        "vault export path resolves outside the vault root after symlink expansion"),
}
