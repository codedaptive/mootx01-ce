// codechi:test zit
use super::super::*;

// ── Chronicle relative-path derivation ──────────────────────────────────
//
// These exercise `relative_chronicle_path`, which compares path components
// via `Path::strip_prefix`. Coverage gap: these run on a Unix host, where
// `\` is an ordinary filename character, so Windows separator handling is
// not reproduced here. Only a live Windows run observes that behaviour.

#[test]
fn relative_chronicle_path_direct_child() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let file = root.join("note.md");
    assert_eq!(relative_chronicle_path(root, &file), Some("note.md".to_string()));
}

#[test]
fn relative_chronicle_path_nested_subdirectory() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let file = root.join("sub").join("deeper").join("note.md");
    assert_eq!(
        relative_chronicle_path(root, &file),
        Some("sub/deeper/note.md".to_string()),
        "relative path is joined with '/' regardless of host OS separator"
    );
}

#[test]
fn relative_chronicle_path_outside_root_returns_none() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("chronicle");
    let unrelated = tmp.path().join("elsewhere").join("note.md");
    assert_eq!(relative_chronicle_path(&root, &unrelated), None);
}

#[test]
fn relative_chronicle_path_file_equal_to_root_returns_none() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    // Degenerate case: stripping root from itself yields an empty
    // relative path, which is not a valid importable file — must be
    // treated as "outside" (failed), not filed under an empty location.
    assert_eq!(relative_chronicle_path(root, root), None);
}

#[test]
fn relative_chronicle_path_matches_real_walk_markdown_files_output() {
    // End-to-end sanity: feed a real walk_markdown_files() result
    // through relative_chronicle_path and confirm every file resolves
    // to a relative path (not None), matching how run_import_chronicle
    // actually uses it.
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("sub")).unwrap();
    fs::write(root.join("top.md"), "t").unwrap();
    fs::write(root.join("sub").join("nested.md"), "n").unwrap();

    let root_canonical = root.canonicalize().unwrap();
    for file in walk_markdown_files(root) {
        let file_canonical = file.canonicalize().unwrap();
        let relative = relative_chronicle_path(&root_canonical, &file_canonical);
        assert!(relative.is_some(), "every walked file must resolve relative to root: {file:?}");
    }
}
