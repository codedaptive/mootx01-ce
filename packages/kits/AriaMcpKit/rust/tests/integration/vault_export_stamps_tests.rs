// codechi:test zit
use std::fs;
use aria_mcp::vault_export_stamps::export_stamps;
use crate::scratch::ScratchDir;

#[test]
fn stamps_only_receipt_paths() {
    let scratch = ScratchDir::new("stamps-receipt");
    for path in ["a.md", "b.md", "c.md"] { fs::write(scratch.join(path), path).unwrap(); }
    let stamps = export_stamps(scratch.path(), &["a.md".into(), "b.md".into()]).unwrap();
    assert_eq!(stamps.keys().map(String::as_str).collect::<Vec<_>>(), vec!["a.md", "b.md"]);
}

#[test]
fn hashes_raw_bytes_including_bom() {
    let scratch = ScratchDir::new("stamps-bom");
    fs::write(scratch.join("a.md"), b"\xef\xbb\xbfhello\n").unwrap();
    let stamps = export_stamps(scratch.path(), &["a.md".into()]).unwrap();
    assert_eq!(stamps["a.md"].sha256, "42c1e65b2c948bb754efb6ac171319d6e97ecb3d9afd4f20bd91b3ded25183c0");
    assert_ne!(stamps["a.md"].sha256, "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03");
}

#[test]
fn duplicate_receipt_paths_produce_one_entry() {
    let scratch = ScratchDir::new("stamps-duplicate");
    fs::write(scratch.join("a.md"), b"note").unwrap();
    let stamps = export_stamps(scratch.path(), &["a.md".into(), "a.md".into()]).unwrap();
    assert_eq!(stamps.keys().map(String::as_str).collect::<Vec<_>>(), vec!["a.md"]);
}

#[cfg(unix)]
#[test]
fn skips_symlinks_and_directories() {
    let scratch = ScratchDir::new("stamps-links");
    fs::write(scratch.join("target.md"), b"note").unwrap();
    std::os::unix::fs::symlink(scratch.join("target.md"), scratch.join("link.md")).unwrap();
    std::os::unix::fs::symlink(scratch.join("absent.md"), scratch.join("broken.md")).unwrap();
    fs::create_dir(scratch.join("directory")).unwrap();
    let stamps = export_stamps(scratch.path(), &["link.md".into(), "broken.md".into(), "directory".into(), "target.md".into()]).unwrap();
    assert_eq!(stamps.keys().map(String::as_str).collect::<Vec<_>>(), vec!["target.md"]);
}

#[test]
fn skips_missing_receipt_path() {
    let scratch = ScratchDir::new("stamps-missing");
    assert!(export_stamps(scratch.path(), &["missing.md".into()]).unwrap().is_empty());
}

#[test]
fn stamps_have_no_drawer_id() {
    let scratch = ScratchDir::new("stamps-no-drawer");
    for path in ["a.md", "b.md"] { fs::write(scratch.join(path), path).unwrap(); }
    let stamps = export_stamps(scratch.path(), &["a.md".into(), "b.md".into()]).unwrap();
    assert_eq!(stamps.keys().map(String::as_str).collect::<Vec<_>>(), vec!["a.md", "b.md"]);
    assert!(stamps.values().all(|entry| entry.drawer_id.is_none()));
}

#[test]
fn stamps_nested_path_under_relative_key() {
    let scratch = ScratchDir::new("stamps-nested");
    fs::create_dir(scratch.join("sub")).unwrap();
    fs::write(scratch.join("sub/n.md"), b"note").unwrap();
    let stamps = export_stamps(scratch.path(), &["sub/n.md".into()]).unwrap();
    assert_eq!(stamps.keys().map(String::as_str).collect::<Vec<_>>(), vec!["sub/n.md"]);
}
