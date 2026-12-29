// codechi:test zut
//! T12 and T16 to T19: canonical paths spelled with a trailing `/.` or `/`, a `.`
//! component, a `..` through a symbolic link, the empty path and a trailing `..`.

use super::support::{
    aside_path, assert_refused_naming, canonical_path, write_file, ASIDE_SUFFIX, CANONICAL,
    PLAINTEXT_ASIDE,
};
use crate::test_support::{entry_names, Scratch};
use crate::*;
use std::path::Path;

/// T12. A canonical path written with a trailing `/.` or a trailing `/` names the same
/// estate as the bare name. With only the aside present, each form refuses, and the
/// recovery is `<dir>/estate.sqlite.pre-encryption`, not a name built from the `.` or the
/// empty last component. The Swift port asserts the same text for the same two forms.
#[test]
fn dot_and_slash_suffixed_canonical_refuse() {
    let scratch = Scratch::new("dot-and-slash-canonical");
    let aside = aside_path(scratch.path());
    write_file(&aside, PLAINTEXT_ASIDE);
    let listing_before = entry_names(scratch.path());

    for suffix in ["/.", "/"] {
        let mut given = canonical_path(scratch.path()).into_os_string();
        given.push(suffix);
        assert_refused_naming(check_pre_encryption_orphan(Path::new(&given)), &aside);
    }

    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the check must not create, rename or remove anything"
    );
}

/// T16. A `.` component in the canonical path is not carried into the aside. The
/// canonical file is absent and the aside sits beside it, so the check refuses. The
/// recovery is the plain `<dir>/estate.sqlite.pre-encryption`, with no `/./` in it.
#[test]
fn dot_component_canonical_refuses_without_dot() {
    let scratch = Scratch::new("dot-component-canonical");
    let aside = aside_path(scratch.path());
    write_file(&aside, PLAINTEXT_ASIDE);
    let given = scratch.path().join(".").join(CANONICAL);
    assert!(
        given.as_os_str().to_string_lossy().contains("/./"),
        "the canonical path must carry the `.` component: {}",
        given.display()
    );
    assert_eq!(
        std::fs::metadata(&given).unwrap_err().kind(),
        std::io::ErrorKind::NotFound,
        "the canonical file must be absent"
    );
    let listing_before = entry_names(scratch.path());

    assert_refused_naming(check_pre_encryption_orphan(&given), &aside);
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the check must not create, rename or remove anything"
    );
}

/// T17 (unix). A symbolic link is a directory component, and both probes walk through it
/// the way the kernel does. `<dir>/link` points at `<dir>/real/sub`, so the canonical
/// `<dir>/link/../estate.sqlite` names `<dir>/real/estate.sqlite`. The `..` is kept as
/// written, so the aside is looked up at `<dir>/link/../estate.sqlite.pre-encryption`,
/// which the kernel resolves to the aside beside the real estate. The check refuses and
/// names that path exactly.
#[cfg(unix)]
#[test]
fn symlinked_directory_component_keeps_dotdot() {
    let scratch = Scratch::new("symlinked-directory-component");
    let aside_name = format!("{CANONICAL}{ASIDE_SUFFIX}");
    let real_dir = scratch.path().join("real");
    let real_sub = real_dir.join("sub");
    std::fs::create_dir_all(&real_sub).expect("create the real directory");
    std::os::unix::fs::symlink(&real_sub, scratch.path().join("link"))
        .expect("create the directory link");
    write_file(&real_dir.join(&aside_name), PLAINTEXT_ASIDE);
    let given = scratch.path().join("link").join("..").join(CANONICAL);
    let expected = scratch.path().join("link").join("..").join(&aside_name);

    // Preconditions: nothing at the real canonical path or the top-level aside, and the
    // expected recovery path resolves to the real aside.
    assert_eq!(
        std::fs::metadata(real_dir.join(CANONICAL))
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::NotFound,
        "nothing may be at the real canonical path"
    );
    assert_eq!(
        std::fs::symlink_metadata(aside_path(scratch.path()))
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::NotFound,
        "nothing may be at the top-level aside"
    );
    assert!(
        std::fs::symlink_metadata(&expected).is_ok(),
        "the expected recovery path must resolve to the real aside"
    );
    let listing_before = entry_names(scratch.path());

    assert_refused_naming(check_pre_encryption_orphan(&given), &expected);
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the check must not create, rename or remove anything"
    );
}

/// T18. The empty path names no file, so the check passes. The builder has no aside for
/// it, and the check returns before it makes any probe.
#[test]
fn empty_canonical_path_passes() {
    assert_eq!(check_pre_encryption_orphan(Path::new("")), Ok(()));
}

/// T19. A canonical path ending in `..` names a directory, so it has no estate file
/// name to build an aside from. `<dir>/missing` does not exist, so the check passes.
/// A `.pre-encryption` file sits in `<dir>`: a check that reduced `<dir>/missing/..`
/// textually to `<dir>` and appended the suffix to an empty name would refuse on it.
/// The kernel never reaches it, because `missing` does not exist.
#[test]
fn trailing_dotdot_canonical_passes() {
    let scratch = Scratch::new("trailing-dotdot-canonical");
    write_file(&scratch.path().join(ASIDE_SUFFIX), PLAINTEXT_ASIDE);

    assert_eq!(
        check_pre_encryption_orphan(&scratch.path().join("missing").join("..")),
        Ok(())
    );
}
