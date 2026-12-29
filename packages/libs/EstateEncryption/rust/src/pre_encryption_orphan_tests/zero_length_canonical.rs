// codechi:test zut
//! T13 to T15 (R-93 ruling 1): a zero-length regular file at the canonical path, or a
//! link to one, counts as absent.

use super::support::{
    aside_path, assert_refused_naming, canonical_path, write_file, PLAINTEXT_ASIDE,
};
use crate::test_support::{entry_names, Scratch};
use crate::*;

/// T13 (R-93 ruling 1). A zero-length regular file at the canonical path is treated as
/// absent. With the aside present the check refuses and names the aside, and the
/// directory is left as it was.
#[test]
fn zero_length_canonical_with_aside_refuses() {
    let scratch = Scratch::new("zero-length-canonical-aside");
    let aside = aside_path(scratch.path());
    write_file(&canonical_path(scratch.path()), b"");
    write_file(&aside, PLAINTEXT_ASIDE);
    let listing_before = entry_names(scratch.path());

    let result = check_pre_encryption_orphan(&canonical_path(scratch.path()));

    assert_refused_naming(result, &aside);
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the check must not create, rename or remove anything"
    );
}

/// T14 (R-93 ruling 1). A zero-length regular file at the canonical path with no aside
/// beside it. The refusal needs the aside, so the check passes and the file is left
/// alone.
#[test]
fn zero_length_canonical_without_aside_passes() {
    let scratch = Scratch::new("zero-length-canonical-no-aside");
    write_file(&canonical_path(scratch.path()), b"");
    let listing_before = entry_names(scratch.path());

    assert_eq!(
        check_pre_encryption_orphan(&canonical_path(scratch.path())),
        Ok(())
    );
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the check must not create, rename or remove anything"
    );
}

/// T15 (unix, R-93 ruling 1). A symbolic link at the canonical path to a zero-length
/// regular file. `stat` follows the link, so the check reaches a followed regular file of
/// length zero. That counts as absent, as T13 does for the file itself. With the aside
/// present the check refuses and names the aside. The link, its target and the aside are
/// left as they were.
#[cfg(unix)]
#[test]
fn symlink_to_zero_length_canonical_with_aside_refuses() {
    let scratch = Scratch::new("symlink-zero-length-canonical");
    let target = scratch.path().join("empty-target");
    write_file(&target, b"");
    std::os::unix::fs::symlink(&target, canonical_path(scratch.path()))
        .expect("create the canonical link");
    let aside = aside_path(scratch.path());
    write_file(&aside, PLAINTEXT_ASIDE);
    let listing_before = entry_names(scratch.path());

    let result = check_pre_encryption_orphan(&canonical_path(scratch.path()));

    assert_refused_naming(result, &aside);
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the check must not create, rename or remove anything"
    );
}
