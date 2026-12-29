// codechi:test zut
//! V16 (case-insensitive volumes only): a case variant of an absent source sibling is
//! refused after the create, and nothing is left.

use super::support::{
    check_attach_refusal, check_bytes_unchanged, check_entries_unchanged, check_still_plaintext,
    wal_source_without_siblings, with_suffix, KEY, SAME_FILE,
};
use crate::test_support::{entry_names, Scratch};
use crate::*;
use std::path::Path;

/// True when `dir` is on a case-insensitive volume: a file made as `probe` is
/// found as `PROBE`. The default macOS volume (APFS) is, and so is NTFS; a Linux
/// ext4 or tmpfs is not. The probe file is removed before this returns.
fn volume_is_case_insensitive(dir: &Path) -> bool {
    let probe = dir.join("probe");
    std::fs::write(&probe, b"x").unwrap();
    let found = std::fs::symlink_metadata(dir.join("PROBE")).is_ok();
    std::fs::remove_file(&probe).unwrap();
    found
}

/// V16 (case-insensitive volumes only). A destination that spells an ABSENT source
/// sibling in another case names that sibling on a case-insensitive volume, but no
/// path comparison sees it: `estate.sqlite-WAL` is not `estate.sqlite-wal` as a
/// string, and it does not exist yet, so the device and inode check of step 4 finds
/// nothing to compare. SQLite opens the source's WAL as `estate.sqlite-wal`, which
/// on such a volume is the file the export would create. The check after the
/// exclusive create (step 7) compares the new file's device and inode with the
/// source and each of its siblings, so the call is refused as the source database
/// and the file it just made is removed. Each spelling changes the case of a
/// different part of the name: the suffix, the base name, or both.
///
/// On a case-sensitive volume (a Linux temp dir) these spellings name different
/// files and there is nothing to refuse, so the test returns early without
/// asserting; the probe says which kind of volume ran.
#[test]
fn a_case_variant_of_an_absent_source_sibling_is_refused_and_nothing_is_left() {
    let scratch = Scratch::new("case-variant-sibling");
    if !volume_is_case_insensitive(scratch.path()) {
        announce_skip(
            "a_case_variant_of_an_absent_source_sibling_is_refused_and_nothing_is_left",
            "the temp volume is case-sensitive: the case-variant guard is not exercised",
        );
        return;
    }
    let source = wal_source_without_siblings(scratch.path());
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());

    let mut failures = Vec::new();
    for spelling in [
        "estate.sqlite-WAL",
        "estate.sqlite-SHM",
        "estate.sqlite-JOURNAL",
        "ESTATE.sqlite-wal",
        "ESTATE.SQLITE-shm",
        "Estate.sqlite-Journal",
    ] {
        let dest = scratch.path().join(spelling);
        let result = export_encrypted_copy(&source, &dest, &KEY);
        let mut one = Vec::new();
        check_attach_refusal(&result, SAME_FILE, &mut one);
        failures.extend(one.into_iter().map(|f| format!("{spelling}: {f}")));
        // The family names must be free again, looked up in either case. A leftover
        // is reported and then removed, so one spelling's failure does not hide the
        // next spelling's result.
        for leftover in [
            dest.clone(),
            with_suffix(&source, "-wal"),
            with_suffix(&source, "-shm"),
            with_suffix(&source, "-journal"),
        ] {
            if std::fs::symlink_metadata(&leftover).is_ok() {
                failures.push(format!("{spelling}: a file is left at {}", leftover.display()));
                let _ = std::fs::remove_file(&leftover);
            }
        }
    }
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
