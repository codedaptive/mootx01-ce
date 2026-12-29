//! Folder swaps during real vault walks and contained reads.

#![cfg(unix)]

use crate::common::TempPath;
use std::os::unix::fs::symlink;
use vault_kit::test_seams::{read_contained_vault_file_after_open, to_ir_before_read};
use vault_kit::VaultKitError;

#[test]
fn walk_reads_from_open_folder_after_swap() {
    let guard = TempPath::dir("vaultkit-folder-swap");
    let vault = guard.path().join("vault");
    let outside = guard.path().join("outside");
    std::fs::create_dir_all(vault.join("nested")).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(vault.join("nested/a.md"), "NESTED A").unwrap();
    std::fs::write(vault.join("safe.md"), "SAFE").unwrap();
    std::fs::write(outside.join("a.md"), "OUTSIDE-SECRET").unwrap();

    let mut swapped = false;
    let notes = to_ir_before_read(&vault, None, &mut |path| {
        if path == vault.join("nested/a.md") {
            std::fs::rename(vault.join("nested"), vault.join(".held")).unwrap();
            symlink(&outside, vault.join("nested")).unwrap();
            swapped = true;
        }
    }).unwrap();

    assert!(swapped);
    let actual: Vec<_> = notes.iter().map(|note| (note.stable_source_key.as_str(), note.flattened_body())).collect();
    assert_eq!(actual, vec![("nested/a", "NESTED A".to_owned()), ("safe", "SAFE".to_owned())]);
    assert!(notes.iter().all(|note| !note.flattened_body().contains("OUTSIDE-SECRET")));
}

#[test]
fn walk_skips_sibling_folder_swapped_before_entry() {
    let guard = TempPath::dir("vaultkit-sibling-swap");
    let vault = guard.path().join("vault");
    let outside = guard.path().join("outside");
    std::fs::create_dir_all(vault.join("a")).unwrap();
    std::fs::create_dir_all(vault.join("b")).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(vault.join("a/x.md"), "A BODY").unwrap();
    std::fs::write(vault.join("b/y.md"), "B BODY").unwrap();
    std::fs::write(outside.join("x.md"), "OUTSIDE-SECRET").unwrap();
    std::fs::write(outside.join("y.md"), "OUTSIDE-SECRET").unwrap();

    let mut first = None;
    let notes = to_ir_before_read(&vault, None, &mut |path| {
        if first.is_some() {
            return;
        }
        let folder = path.parent().unwrap().file_name().unwrap().to_str().unwrap();
        let other = if folder == "a" { "b" } else { "a" };
        std::fs::rename(vault.join(other), vault.join(format!(".held-{other}"))).unwrap();
        symlink(&outside, vault.join(other)).unwrap();
        first = Some(folder.to_owned());
    }).unwrap();

    let expected = match first.as_deref() {
        Some("a") => vec![("a/x", "A BODY".to_owned())],
        Some("b") => vec![("b/y", "B BODY".to_owned())],
        _ => panic!("the walk must visit one of the folders"),
    };
    let actual: Vec<_> = notes.iter().map(|note| (note.stable_source_key.as_str(), note.flattened_body())).collect();
    assert_eq!(actual, expected);
    assert!(notes.iter().all(|note| !note.flattened_body().contains("OUTSIDE-SECRET")));
}

fn contained_read_folder_swap(replace_with_folder: bool, expected: &str) {
    let guard = TempPath::dir("vaultkit-contained-folder-swap");
    let vault = guard.path().join("vault");
    let outside = guard.path().join("outside");
    std::fs::create_dir_all(vault.join("sub")).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(vault.join("sub/note.md"), "inside").unwrap();
    std::fs::write(outside.join("note.md"), "OUTSIDE-SECRET").unwrap();

    let mut swapped = false;
    let result = read_contained_vault_file_after_open(&vault, "sub/note.md", &mut |_| {
        std::fs::rename(vault.join("sub"), vault.join(".held")).unwrap();
        if replace_with_folder {
            std::fs::create_dir(vault.join("sub")).unwrap();
            std::fs::write(vault.join("sub/note.md"), "REPLACED").unwrap();
        } else {
            symlink(&outside, vault.join("sub")).unwrap();
        }
        swapped = true;
    });
    assert!(swapped);
    assert!(matches!(&result, Err(VaultKitError::AdapterError(message))
        if message == expected), "{result:?}");
}

macro_rules! contained_read_folder_swap_rows {
    ($($name:ident => ($replacement:expr, $expected:expr),)*) => {
        $(#[test] fn $name() { contained_read_folder_swap($replacement, $expected); })*
    };
}

contained_read_folder_swap_rows! {
    contained_read_refuses_folder_swapped_after_open => (false,
        "vault export path resolves outside the vault root after symlink expansion"),
    contained_read_refuses_folder_replaced_after_open => (true,
        "vault export path changed while it was opened"),
}
