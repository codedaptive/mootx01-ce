// codechi:test zit
use super::super::*;

// ── Chronicle file walker ─────────────────────────────────────────────────

#[test]
fn walk_markdown_files_returns_only_md_files_sorted() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::write(root.join("a.md"), "a").unwrap();
    fs::write(root.join("b.md"), "b").unwrap();
    fs::write(root.join("c.txt"), "c").unwrap();
    let files = walk_markdown_files(root);
    assert_eq!(files.len(), 2);
    assert!(files[0].file_name().unwrap().to_string_lossy().starts_with('a'));
    assert!(files[1].file_name().unwrap().to_string_lossy().starts_with('b'));
}

#[test]
fn walk_markdown_files_skips_hidden() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::write(root.join("visible.md"), "v").unwrap();
    fs::write(root.join(".hidden.md"), "h").unwrap();
    let files = walk_markdown_files(root);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].file_name().unwrap(), "visible.md");
}

#[test]
fn walk_markdown_files_recurses_into_subdirectories() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("sub")).unwrap();
    fs::write(root.join("top.md"), "t").unwrap();
    fs::write(root.join("sub").join("nested.md"), "n").unwrap();
    let files = walk_markdown_files(root);
    assert_eq!(files.len(), 2);
}
