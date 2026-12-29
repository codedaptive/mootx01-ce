//! `count_vault_notes`: which entries of a vault folder count as notes.
//!
//! Integration group: it builds vault folders, files and a symlink in
//! temporary directories and counts them on disk.

use mootx01_cli::community::obsidian::count_vault_notes;
use std::fs;

#[test]
fn counts_visible_md_extensions_recursively_and_case_sensitively() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("nested")).unwrap();
    fs::create_dir(root.path().join(".hidden")).unwrap();
    for name in ["one.md", "two.MD", "note.md.txt", ".secret.md", "nested/two.md", ".hidden/three.md"] {
        fs::write(root.path().join(name), "note").unwrap();
    }
    assert_eq!(count_vault_notes(root.path()), 2);
}

#[test]
fn missing_vault_has_no_notes() {
    let root = tempfile::tempdir().unwrap();
    assert_eq!(count_vault_notes(&root.path().join("missing")), 0);
}

#[cfg(unix)]
#[test]
fn does_not_descend_into_symlinked_directories() {
    let root = tempfile::tempdir().unwrap();
    let external = tempfile::tempdir().unwrap();
    fs::write(external.path().join("outside.md"), "outside").unwrap();
    std::os::unix::fs::symlink(external.path(), root.path().join("link")).unwrap();
    assert_eq!(count_vault_notes(root.path()), 0);
}
