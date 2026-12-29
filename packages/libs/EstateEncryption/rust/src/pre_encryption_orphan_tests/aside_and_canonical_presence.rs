// codechi:test zut
//! T1 to T4: the aside alone refuses; the canonical file present, neither file, or
//! only the aside's `-wal` and `-shm` pass.

use super::support::{
    aside_path, assert_refused_naming, canonical_path, write_file, PLAINTEXT_ASIDE,
};
use crate::test_support::{entry_names, Scratch};
use crate::*;
use std::ffi::OsString;

/// T1. An aside on its own is a refusal. The error names the aside as the recovery
/// file, and the directory is left as it was: nothing is created at the canonical
/// path.
#[test]
fn orphan_aside_alone_refuses() {
    let scratch = Scratch::new("orphan-aside-alone");
    let aside = aside_path(scratch.path());
    write_file(&aside, PLAINTEXT_ASIDE);
    let listing_before = entry_names(scratch.path());
    assert_eq!(
        listing_before,
        vec![OsString::from("estate.sqlite.pre-encryption")],
        "the fixture must hold exactly the aside"
    );

    let result = check_pre_encryption_orphan(&canonical_path(scratch.path()));

    assert_refused_naming(result, &aside);
    assert_eq!(
        entry_names(scratch.path()),
        listing_before,
        "the check must not create, rename or remove anything"
    );
}

/// T2. With the canonical file present beside the aside, the estate is not missing,
/// so the check passes. The canonical file holds bytes (non-empty) here. A zero-length
/// regular file at that path does not count as present: it refuses with the aside
/// beside it (T13).
#[test]
fn aside_with_canonical_present_passes() {
    let scratch = Scratch::new("aside-with-canonical");
    write_file(&canonical_path(scratch.path()), b"any bytes at all");
    write_file(&aside_path(scratch.path()), PLAINTEXT_ASIDE);

    assert_eq!(
        check_pre_encryption_orphan(&canonical_path(scratch.path())),
        Ok(())
    );
}

/// T3. An empty directory holds neither file, so the check passes. The detector
/// classifies the same canonical path as `Absent`, as it does today.
#[test]
fn neither_present_passes() {
    let scratch = Scratch::new("neither-present");
    let canonical = canonical_path(scratch.path());

    assert_eq!(check_pre_encryption_orphan(&canonical), Ok(()));
    assert_eq!(detect_estate_file_state(&canonical), EstateFileState::Absent);
    assert!(
        entry_names(scratch.path()).is_empty(),
        "the check must not create anything in an empty directory"
    );
}

/// T4. The aside's `-wal` and `-shm` siblings are never consulted. Alone they are
/// not an orphan, so the check passes (R-92 filter discipline).
#[test]
fn wal_shm_sibling_alone_passes() {
    let scratch = Scratch::new("wal-shm-sibling");
    write_file(&scratch.path().join("estate.sqlite.pre-encryption-wal"), b"wal");
    write_file(&scratch.path().join("estate.sqlite.pre-encryption-shm"), b"shm");

    assert_eq!(
        check_pre_encryption_orphan(&canonical_path(scratch.path())),
        Ok(())
    );
}
