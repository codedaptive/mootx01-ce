// codechi:test zut
//! T5 to T9: dangling links at the aside and the canonical path, a directory at the
//! canonical path, and the stat and lstat errors that pass or refuse.

use super::support::{aside_path, canonical_path, write_file, CANONICAL, PLAINTEXT_ASIDE};
#[cfg(unix)]
use super::support::{assert_refused_naming, ASIDE_SUFFIX};
#[cfg(unix)]
use crate::test_support::entry_names;
use crate::test_support::Scratch;
use crate::*;

/// T5 (unix). A dangling symbolic link at the aside is still an entry. `lstat`
/// sees the link itself, not its missing target, so the check refuses and names
/// the aside. The link stays where it is.
#[cfg(unix)]
#[test]
fn dangling_symlink_aside_refuses() {
    let scratch = Scratch::new("dangling-aside");
    let aside = aside_path(scratch.path());
    std::os::unix::fs::symlink(scratch.path().join("no-such-target"), &aside)
        .expect("create the dangling aside");
    let listing_before = entry_names(scratch.path());

    let result = check_pre_encryption_orphan(&canonical_path(scratch.path()));

    assert_refused_naming(result, &aside);
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the check must not create, rename or remove anything"
    );
}

/// T6 (unix). A dangling symbolic link at the canonical path has no target, so `stat` of
/// it answers NotFound and the estate counts as absent. With a regular aside beside it the
/// check refuses and names the aside. The link stays where it is, and the listing is
/// unchanged.
#[cfg(unix)]
#[test]
fn dangling_symlink_canonical_with_aside_refuses() {
    let scratch = Scratch::new("dangling-canonical");
    let canonical = canonical_path(scratch.path());
    std::os::unix::fs::symlink(scratch.path().join("no-such-target"), &canonical)
        .expect("create the dangling canonical link");
    let aside = aside_path(scratch.path());
    write_file(&aside, PLAINTEXT_ASIDE);
    assert_eq!(
        std::fs::metadata(&canonical).unwrap_err().kind(),
        std::io::ErrorKind::NotFound,
        "the dangling link's target must be missing"
    );
    let listing_before = entry_names(scratch.path());

    let result = check_pre_encryption_orphan(&canonical);

    assert_refused_naming(result, &aside);
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the check must not create, rename or remove anything"
    );
}

/// T7. A directory at the canonical path is an entry, whatever kind of entry it is.
/// The estate is not missing, so the check passes.
#[test]
fn directory_canonical_passes() {
    let scratch = Scratch::new("directory-canonical");
    std::fs::create_dir(canonical_path(scratch.path())).expect("create the canonical directory");
    write_file(&aside_path(scratch.path()), PLAINTEXT_ASIDE);

    assert_eq!(
        check_pre_encryption_orphan(&canonical_path(scratch.path())),
        Ok(())
    );
}

/// T8. A regular file used as a directory makes `stat` of the canonical path fail
/// with ENOTDIR (NotFound on platforms that report it that way). The canonical
/// entry is not proven absent, so the check passes. The aside under the same file
/// would fail the same way, so a pass here shows the canonical step returned first.
#[test]
fn canonical_stat_error_passes() {
    let scratch = Scratch::new("canonical-stat-error");
    write_file(&scratch.path().join("blocker"), b"a regular file");
    let canonical = scratch.path().join("blocker").join(CANONICAL);

    assert_eq!(check_pre_encryption_orphan(&canonical), Ok(()));
    assert_eq!(
        detect_estate_file_state(&canonical),
        EstateFileState::Ciphertext,
        "the classifier must not call an unprovable canonical path absent"
    );
}

/// T9 (unix). The canonical name is 250 bytes, a valid name that does not exist, so
/// its `stat` fails with ENOENT. The aside name is 265 bytes, over NAME_MAX (255),
/// so its `lstat` fails with ENAMETOOLONG. An error other than NotFound on the aside
/// refuses, because an entry may be there. The refusal names the aside, and nothing
/// is created.
#[cfg(unix)]
#[test]
fn aside_lstat_error_refuses() {
    let scratch = Scratch::new("aside-lstat-error");
    let name = "a".repeat(250);
    let canonical = scratch.path().join(&name);
    let aside = scratch.path().join(format!("{name}{ASIDE_SUFFIX}"));

    // Preconditions: the canonical stat is NotFound and the aside lstat is some
    // other error. Without both, the test would not exercise the aside branch.
    assert_eq!(
        format!("{name}{ASIDE_SUFFIX}").len(),
        265,
        "the aside name must exceed NAME_MAX (255)"
    );
    assert_eq!(
        std::fs::metadata(&canonical).unwrap_err().kind(),
        std::io::ErrorKind::NotFound,
        "the canonical stat must answer NotFound"
    );
    assert_ne!(
        std::fs::symlink_metadata(&aside).unwrap_err().kind(),
        std::io::ErrorKind::NotFound,
        "the aside lstat must fail with something other than NotFound"
    );
    let listing_before = entry_names(scratch.path());

    let result = check_pre_encryption_orphan(&canonical);

    assert_refused_naming(result, &aside);
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the check must not create, rename or remove anything"
    );
}
