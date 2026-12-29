// codechi:test zut
//! T20 and T21 (unix): a link at the canonical path to a non-empty file, and a link
//! loop, both pass.

use super::support::{aside_path, canonical_path, write_file, PLAINTEXT_ASIDE};
use crate::test_support::{entry_names, Scratch};
use crate::*;
use std::ffi::OsString;

/// T20 (unix, R-93 ruling 1). A symbolic link at the canonical path to a non-empty regular
/// file is that file for this check. `stat` follows the link and finds bytes, so the estate
/// is present and the check passes with the aside beside it. T2 pins the same answer for the
/// regular file itself. No other vector pins a link to a non-empty target. The listing is
/// unchanged.
#[cfg(unix)]
#[test]
fn symlink_to_nonempty_canonical_passes() {
    let scratch = Scratch::new("symlink-nonempty-canonical");
    let target = scratch.path().join("full-target.sqlite");
    write_file(&target, &[0xA5u8; 32]);
    std::os::unix::fs::symlink(&target, canonical_path(scratch.path()))
        .expect("create the canonical link");
    write_file(&aside_path(scratch.path()), PLAINTEXT_ASIDE);
    let listing_before = entry_names(scratch.path());
    assert_eq!(
        listing_before,
        vec![
            OsString::from("estate.sqlite"),
            OsString::from("estate.sqlite.pre-encryption"),
            OsString::from("full-target.sqlite"),
        ],
        "the fixture must hold the link, its target and the aside"
    );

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

/// T21 (unix, R-93 ruling 1). The canonical name is a symbolic link loop: `estate.sqlite`
/// points at `loop-b`, and `loop-b` points back. `stat` follows the chain and fails with
/// ELOOP, which is not NotFound, so the canonical entry is not proven absent and the check
/// passes, as T8 does for ENOTDIR. The aside is planted beside the loop, so the pass is a
/// real discrimination: a check that treated ELOOP as absent would refuse here.
#[cfg(unix)]
#[test]
fn symlink_loop_canonical_passes() {
    let scratch = Scratch::new("symlink-loop-canonical");
    let canonical = canonical_path(scratch.path());
    let loop_b = scratch.path().join("loop-b");
    std::os::unix::fs::symlink(&loop_b, &canonical).expect("create the canonical link");
    std::os::unix::fs::symlink(&canonical, &loop_b).expect("create the loop's return link");
    write_file(&aside_path(scratch.path()), PLAINTEXT_ASIDE);
    let listing_before = entry_names(scratch.path());
    assert_eq!(
        listing_before,
        vec![
            OsString::from("estate.sqlite"),
            OsString::from("estate.sqlite.pre-encryption"),
            OsString::from("loop-b"),
        ],
        "the fixture must hold the loop and the aside"
    );
    // Preconditions: the canonical name is a link that exists, and following it fails with
    // something other than NotFound. Without both, the test would not exercise the loop.
    assert!(
        std::fs::symlink_metadata(&canonical).is_ok(),
        "the canonical link itself must exist"
    );
    assert_ne!(
        std::fs::metadata(&canonical).unwrap_err().kind(),
        std::io::ErrorKind::NotFound,
        "following the loop must fail with something other than NotFound"
    );

    assert_eq!(check_pre_encryption_orphan(&canonical), Ok(()));
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the check must not create, rename or remove anything"
    );
}
