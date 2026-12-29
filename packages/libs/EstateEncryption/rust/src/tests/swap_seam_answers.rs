// codechi:test zut
//! How the reporting swap classifies a seam's answer that names the input another way,
//! a looping `-wal` link, and an lstat that fails (T7 to T10).

use crate::*;
use super::support::*;
use std::path::{Path, PathBuf};

/// A second spelling of `path` that names the same file: the parent directory is
/// reached through `..` and named again. `Path` equality compares components and
/// does not normalise `..`, so the spelling is a different `PathBuf` from `path`
/// while both reach the same directory entry.
fn other_spelling(path: &Path) -> PathBuf {
    let parent = path.parent().expect("a swapped path has a parent");
    let parent_name = parent.file_name().expect("the parent has a name");
    let file_name = path.file_name().expect("a swapped path has a file name");
    parent.join("..").join(parent_name).join(file_name)
}

/// T7. SPEC § 5.3 step 4 rule 3: a seam that answers `Ok` with a spelling of the
/// path it was given, and moves nothing. The answer is not equal to the input,
/// so rule 2 does not apply, and the swap lstats the input path. The file is
/// still there, so it is reported untrashed at its input path, and `trashed_*`
/// stays `None`. The same classification applies to each sibling.
#[test]
fn respelled_seam_answer_for_an_unmoved_file_reports_it_untrashed() {
    let dir = tmp_dir("reporting-other-spelling");
    let (original, copy) = reporting_fixture(&dir, &["-wal", "-shm"]);
    let aside = dir.join("estate.sqlite.pre-encryption");
    // The seam checks its own answer at the moment it is produced: the spelling
    // must differ from the input as a `Path`, and it must resolve to a file. A
    // failed check panics inside the seam, before the swap classifies the answer.
    let trash: TrashItem = Box::new(|p: &Path| -> std::io::Result<PathBuf> {
        let spelling = other_spelling(p);
        assert!(spelling.as_path() != p, "the spelling must differ from {p:?}");
        assert!(spelling.exists(), "the spelling {spelling:?} must resolve to a file");
        Ok(spelling)
    });

    let files = swap_in_encrypted_copy_reporting(&original, &copy, &trash).unwrap();

    assert_eq!(
        files,
        SwapFiles {
            trashed_original_url: None,
            untrashed_original_path: Some(aside.display().to_string()),
            siblings: vec![
                SiblingOutcome {
                    suffix: "-wal".into(),
                    trashed_url: None,
                    untrashed_path: Some(sidelined(&dir, "-wal").display().to_string()),
                },
                SiblingOutcome {
                    suffix: "-shm".into(),
                    trashed_url: None,
                    untrashed_path: Some(sidelined(&dir, "-shm").display().to_string()),
                },
            ],
        }
    );
    // Nothing moved after the swap put the files in place: the aside original and
    // both sidelined siblings are still at their paths, and the canonical path
    // holds the encrypted copy.
    assert!(aside.exists(), "the aside original must still exist");
    assert!(sidelined(&dir, "-wal").exists(), "the aside -wal must still exist");
    assert!(sidelined(&dir, "-shm").exists(), "the aside -shm must still exist");
    assert_eq!(std::fs::read(&original).unwrap(), COPY_BYTES);
    assert_eq!(std::fs::read(&aside).unwrap(), ORIGINAL_BYTES);
    let _ = std::fs::remove_dir_all(&dir);
}

/// T8. SPEC § 5.3 step 1: `-wal` is a symlink that points to itself. `stat` on it
/// fails with ELOOP, and `Path::exists` reports false. The swap uses `lstat` to
/// find a sibling, so the link is found, moved aside, and reported as a sibling.
/// The retaining seam leaves it at its sidelined path, untrashed.
#[cfg(unix)]
#[test]
fn looping_wal_symlink_is_moved_aside_and_reported_untrashed() {
    let dir = tmp_dir("reporting-wal-loop");
    let (original, copy) = reporting_fixture(&dir, &[]);
    let wal = dir.join("estate.sqlite-wal");
    std::os::unix::fs::symlink(&wal, &wal).unwrap();
    let aside = dir.join("estate.sqlite.pre-encryption");
    let aside_wal = sidelined(&dir, "-wal");
    // Test premise: `stat` cannot follow the loop, and `lstat` sees the link.
    assert!(std::fs::metadata(&wal).is_err(), "test premise: stat must fail on the loop");
    assert!(std::fs::symlink_metadata(&wal).is_ok(), "test premise: lstat must see the link");

    let files = swap_in_encrypted_copy_reporting(&original, &copy, &default_trash()).unwrap();

    assert_eq!(files.trashed_original_url, None);
    assert_eq!(files.untrashed_original_path, Some(aside.display().to_string()));
    assert_eq!(
        files.siblings,
        vec![SiblingOutcome {
            suffix: "-wal".into(),
            trashed_url: None,
            untrashed_path: Some(aside_wal.display().to_string()),
        }]
    );
    // The link itself was moved, not followed: the aside name is a link, and the
    // canonical `-wal` name is gone.
    assert!(
        std::fs::symlink_metadata(&aside_wal).is_ok(),
        "the moved link must sit at {aside_wal:?}"
    );
    let gone = std::fs::symlink_metadata(&wal).unwrap_err();
    assert_eq!(gone.kind(), std::io::ErrorKind::NotFound, "{wal:?} must be gone: {gone}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// T9. SPEC § 5.3 step 4 rule 3: the estate sits in a folder reached through a
/// symlink, and the seam answers `Ok(std::fs::canonicalize(input))`, moving
/// nothing. The canonical path names the same file but is a different `PathBuf`,
/// so rule 2 does not apply and the swap lstats the input path. Every file is
/// still there, so each is reported untrashed at its input path and `trashed_*`
/// stays `None`.
#[cfg(unix)]
#[test]
fn canonicalizing_seam_answer_for_an_unmoved_file_reports_it_untrashed() {
    let dir = tmp_dir("reporting-canonicalize");
    let real = dir.join("real");
    std::fs::create_dir_all(&real).unwrap();
    let linked = dir.join("linked");
    std::os::unix::fs::symlink(&real, &linked).unwrap();
    let (original, copy) = reporting_fixture(&linked, &["-wal", "-shm"]);
    let aside = linked.join("estate.sqlite.pre-encryption");
    // The seam checks the premise for every item before it answers: the canonical
    // path must differ from the input as a `Path`.
    let trash: TrashItem = Box::new(|p: &Path| -> std::io::Result<PathBuf> {
        let canonical = std::fs::canonicalize(p)?;
        assert!(canonical.as_path() != p, "canonical {canonical:?} must differ from {p:?}");
        Ok(canonical)
    });

    let files = swap_in_encrypted_copy_reporting(&original, &copy, &trash).unwrap();

    assert_eq!(
        files,
        SwapFiles {
            trashed_original_url: None,
            untrashed_original_path: Some(aside.display().to_string()),
            siblings: vec![
                SiblingOutcome {
                    suffix: "-wal".into(),
                    trashed_url: None,
                    untrashed_path: Some(sidelined(&linked, "-wal").display().to_string()),
                },
                SiblingOutcome {
                    suffix: "-shm".into(),
                    trashed_url: None,
                    untrashed_path: Some(sidelined(&linked, "-shm").display().to_string()),
                },
            ],
        }
    );
    assert!(aside.exists(), "the aside original must still exist");
    assert!(sidelined(&linked, "-wal").exists(), "the aside -wal must still exist");
    assert!(sidelined(&linked, "-shm").exists(), "the aside -shm must still exist");
    let _ = std::fs::remove_dir_all(&dir);
}

/// T10. SPEC § 5.3 step 4 rule 3, the fail-safe arm: the seam answers `Ok` with
/// another path, and the lstat of the input path fails with something other than
/// NotFound. The seam removes search permission from the folder that holds the
/// estate (mode 000) and moves nothing, so the lstat fails with a permission
/// error. The move cannot be proved, so the original is reported untrashed at its
/// input path.
/// Skipped under euid 0, where mode 000 denies nothing and the lstat succeeds.
#[cfg(unix)]
#[test]
fn lstat_failure_other_than_not_found_reports_untrashed() {
    use std::os::unix::fs::PermissionsExt;
    if skip_if_root(
        "lstat_failure_other_than_not_found_reports_untrashed",
        "euid 0 ignores mode 000, so this gate proves nothing as root",
    ) {
        return;
    }
    let dir = tmp_dir("reporting-lstat-denied");
    let estate_dir = dir.join("estate");
    // Restores the folder from mode 000 and removes the scratch tree on drop, so a
    // panic, a failed premise included, leaves nothing behind.
    let _scratch = ScratchTree {
        root: dir.clone(),
        locked: Some(estate_dir.clone()),
    };
    std::fs::create_dir_all(&estate_dir).unwrap();
    let (original, copy) = reporting_fixture(&estate_dir, &[]);
    let aside = estate_dir.join("estate.sqlite.pre-encryption");
    let locked = estate_dir.clone();
    let elsewhere = dir.join("elsewhere");
    let trash: TrashItem = Box::new(move |p: &Path| -> std::io::Result<PathBuf> {
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000))?;
        // Premise: the lstat the swap makes next fails, and not with NotFound.
        let probe = std::fs::symlink_metadata(p).expect_err("lstat must fail under mode 000");
        assert_ne!(probe.kind(), std::io::ErrorKind::NotFound, "premise: {probe}");
        Ok(elsewhere.clone())
    });

    let result = swap_in_encrypted_copy_reporting(&original, &copy, &trash);
    std::fs::set_permissions(&estate_dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    let files = result.unwrap();

    assert_eq!(
        files,
        SwapFiles {
            trashed_original_url: None,
            untrashed_original_path: Some(aside.display().to_string()),
            siblings: vec![],
        }
    );
    assert!(aside.exists(), "the aside original must still exist");
}
