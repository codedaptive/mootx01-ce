//! Containment refuses absolute paths, backslashes, empty, `.` and `..` fields, leading `~`, and `:` in any
//! component on write and read routes, with or without a combining mark after the character,
//! but accepts non-leading `~` and a field that starts with a combining mark.
//! Swift twins are in `Tests/VaultKitTests/ObsidianAdapterTests.swift`, except
//! `from_ir_writes_leading_combining_mark_names`, whose twin `fromIRWritesLeadingCombiningMarkNames` is in
//! `Tests/Integration/VaultKitIntegrationTests/ObsidianAdapterContainedParentTests.swift`.

use vault_kit::{ObsidianAdapter, VaultAdapter, VaultKitError};

use crate::common;
use common::{corpus_with_key, TempPath};

// On Windows `Path::is_absolute()` needs a drive prefix, so the absolute vector carries one
// there; on both, the absolute-path arm refuses it.
const ABSOLUTE: &str = if cfg!(windows) { "C:/absolute/path.md" } else { "/absolute/path.md" };

#[test]
fn from_ir_rejects_forbidden_paths_without_writing() {
    let cases = [
        "a/./b", "a//b", "~notes", "~/x", "C:secret.md", "safe/C:secret.md", "a:b", "a:\u{301}b",
        ABSOLUTE, "~\u{301}notes", "a\\\u{301}b", "/\u{301}notes", "a//\u{301}b",
        "a/../\u{301}b",
    ];
    let outcomes: Vec<_> = cases
        .iter()
        .map(|&key| {
            let vault = TempPath::dir("vk-sec");
            let before: Vec<_> = std::fs::read_dir(vault.path()).unwrap().collect();
            assert!(before.is_empty());
            let result = ObsidianAdapter::new().from_ir(&corpus_with_key(key), vault.path());
            let after: Vec<_> = std::fs::read_dir(vault.path()).unwrap().collect();
            (key, matches!(result, Err(VaultKitError::AdapterError(_))), after.is_empty())
        })
        .collect();
    assert_eq!(outcomes, vec![
        ("a/./b", true, true), ("a//b", true, true), ("~notes", true, true), ("~/x", true, true),
        ("C:secret.md", true, true), ("safe/C:secret.md", true, true),
        ("a:b", true, true), ("a:\u{301}b", true, true), (ABSOLUTE, true, true),
        ("~\u{301}notes", true, true), ("a\\\u{301}b", true, true),
        ("/\u{301}notes", true, true), ("a//\u{301}b", true, true),
        ("a/../\u{301}b", true, true),
    ]);
    // The row above shows only "some AdapterError"; this names the arm that refused it.
    let vault = TempPath::dir("vk-sec");
    let result = ObsidianAdapter::new().from_ir(&corpus_with_key(ABSOLUTE), vault.path());
    assert!(
        matches!(&result, Err(VaultKitError::AdapterError(message))
            if message.contains("must be relative, not absolute")),
        "expected the absolute-path refusal for '{ABSOLUTE}', got {result:?}"
    );
}

#[test]
fn from_ir_accepts_nonleading_tilde() {
    for (key, path) in [("a/~b", "a/~b.md"), ("a~", "a~.md")] {
        let vault = TempPath::dir("vk-sec");
        let result = ObsidianAdapter::new().from_ir(&corpus_with_key(key), vault.path());
        assert!(result.is_ok(), "{key}: {result:?}");
        assert!(vault.path().join(path).is_file(), "{path} was not written");
    }
}

#[test]
fn from_ir_writes_leading_combining_mark_names() {
    for (key, path) in [("\u{301}b", "\u{301}b.md"), ("\u{301}dir/x", "\u{301}dir/x.md")] {
        let vault = TempPath::dir("vk-sec");
        let result = ObsidianAdapter::new().from_ir(&corpus_with_key(key), vault.path());
        assert!(result.is_ok(), "{key}: {result:?}");
        assert!(vault.path().join(path).is_file(), "{path} was not written");
    }
}

#[test]
fn read_rejects_forbidden_names() {
    let leading_drive = if cfg!(windows) {
        "must not carry a drive or UNC prefix"
    } else {
        "must not contain ':'"
    };
    let cases = [
        ("~notes.md", "must not start with '~'"),
        ("~\u{301}notes.md", "must not start with '~'"),
        ("a\\\u{301}b.md", "must use '/' separators only"),
        ("a//\u{301}b.md", "contains a forbidden component"),
        ("a/../\u{301}b.md", "contains a forbidden component"),
        ("C:secret.md", leading_drive),
        ("safe/C:secret.md", "must not contain ':'"),
        ("a:b", leading_drive),
        ("a:\u{301}b", leading_drive),
        (ABSOLUTE, "must be relative, not absolute"),
    ];
    let outcomes: Vec<_> = cases.iter().map(|&(path, fragment)| {
        let vault = TempPath::dir("vk-sec");
        if path == "~notes.md" || path == "~\u{301}notes.md" {
            std::fs::write(vault.path().join(path), "note").unwrap();
        }
        let result = vault_kit::test_seams::read_contained_vault_file(vault.path(), path);
        (path, matches!(&result, Err(VaultKitError::AdapterError(message)) if message.contains(fragment)))
    }).collect();
    assert_eq!(outcomes, vec![
        ("~notes.md", true), ("~\u{301}notes.md", true), ("a\\\u{301}b.md", true),
        ("a//\u{301}b.md", true), ("a/../\u{301}b.md", true),
        ("C:secret.md", true), ("safe/C:secret.md", true),
        ("a:b", true), ("a:\u{301}b", true), (ABSOLUTE, true),
    ]);
}

#[test]
fn read_rejects_trailing_empty_path_component() {
    let vault = TempPath::dir("vk-sec");
    std::fs::create_dir(vault.path().join("a")).unwrap();
    let result = vault_kit::test_seams::read_contained_vault_file(vault.path(), "a/");
    assert!(
        matches!(&result, Err(VaultKitError::AdapterError(message))
            if message.contains("vault-relative path contains a forbidden component")),
        "expected forbidden-component AdapterError for 'a/', got {result:?}"
    );
}
