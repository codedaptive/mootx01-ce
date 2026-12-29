// codechi:test zut
//! T22 (R-93 ruling 5): a relative canonical path is joined to the current directory.

use super::support::{
    aside_path, assert_refused_naming, write_file, ASIDE_SUFFIX, CANONICAL, PLAINTEXT_ASIDE,
};
use crate::test_support::{entry_names, Scratch};
use crate::*;
use std::path::{Component, Path, PathBuf};

/// T22 (R-93 ruling 5, relative path). A relative canonical path is joined to the current
/// directory before the aside is built, so the refusal names the aside under that
/// directory. The temp file is reached with one `..` per normal component of the current
/// directory, then the file's absolute path without its root. The `..` stay in the recovery
/// as written. The test reads the current directory and never changes it, because the tests
/// run in parallel and the working directory is process-wide.
#[test]
fn relative_canonical_refuses_with_joined_recovery() {
    let scratch = Scratch::new("relative-canonical");
    assert!(
        scratch.path().is_absolute(),
        "the scratch directory must be absolute: {}",
        scratch.path().display()
    );
    let aside = aside_path(scratch.path());
    write_file(&aside, PLAINTEXT_ASIDE);
    let listing_before = entry_names(scratch.path());

    let cwd = std::env::current_dir().expect("the test process has a current directory");
    let mut relative = PathBuf::new();
    for _ in cwd
        .components()
        .filter(|c| matches!(c, Component::Normal(_)))
    {
        relative.push("..");
    }
    for component in scratch.path().components() {
        if let Component::Normal(name) = component {
            relative.push(name);
        }
    }
    let relative_canonical = relative.join(CANONICAL);
    let relative_aside = relative.join(format!("{CANONICAL}{ASIDE_SUFFIX}"));
    let expected = format!(
        "{}/{}{ASIDE_SUFFIX}",
        cwd.display(),
        relative_canonical.display()
    );

    // Preconditions: from the current directory the relative canonical path is absent, and
    // the relative aside path reaches the real aside. Without both, the test would not
    // exercise the join.
    assert_eq!(
        std::fs::metadata(&relative_canonical).unwrap_err().kind(),
        std::io::ErrorKind::NotFound,
        "the relative canonical path must be absent"
    );
    assert!(
        std::fs::symlink_metadata(&relative_aside).is_ok(),
        "the relative aside path must reach the real aside"
    );

    assert_refused_naming(
        check_pre_encryption_orphan(&relative_canonical),
        Path::new(&expected),
    );
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the check must not create, rename or remove anything"
    );
}
