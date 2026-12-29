//! R-243: the sidelined-name pre-clean when the estate has no sibling for that name, and
//! a directory at the estate's own `-wal`, which is a sibling and is moved.

use super::support::{
    assert_planted_directory_intact, assert_regular_file_holds, family_path, plant_swap_fixture,
    planted_directory, recording_trash, retain_trash, sidelined_bytes, COPY_BYTES,
    ORIGINAL_BYTES, SHM_BYTES, STALE_BYTES,
};
#[cfg(unix)]
use crate::test_support::inode;
use crate::test_support::Scratch;
use estate_encryption::*;
use std::path::Path;

// ─────────────────────────────────────────────────────────────────────────────
// R-243: the sidelined-name pre-clean runs whether or not the estate has that
// sibling. Step 1 looks at `<estate>.pre-encryption-wal` and `-shm` first, refuses a
// directory there, and unlinks a file or link there, and only then probes the sibling.
// ─────────────────────────────────────────────────────────────────────────────

/// Fails the test unless nothing is at `path`. The check is an lstat, so a file, a
/// directory or a dangling link at the name all fail it, and only `NotFound` passes.
fn assert_nothing_at(path: &Path) {
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        other => panic!("nothing may be at {}: {other:?}", path.display()),
    }
}

/// R-243 (a). The estate has no sibling for one of `-wal` and `-shm`, and a directory with a
/// file inside it sits at that suffix's sidelined name `<estate>.pre-encryption{suffix}`.
/// The other sibling stays planted. The public reporting swap, called directly with a
/// retaining seam, ends in `SwapFailed` with exactly this cause, and no OS error text:
/// `could not clear <sidelined>: it is a directory`. The refusal comes from the pre-clean
/// of the sidelined name and not from a move of a sibling, because there is no sibling to
/// move. Both suffixes are run. For `-shm`, the `-wal` sibling was moved before the
/// refusal, so the unwind must move it back to the estate's `-wal`. The directory keeps its
/// inode, its file and its bytes, the canonical path holds the original's bytes, no aside
/// link and no encrypted copy is left, and the trash seam is never called.
#[test]
fn no_sibling_directory_at_sidelined_name_fails_the_reporting_swap() {
    // (the suffix with no original sibling, the suffix whose sibling stays planted)
    let cases = [("-wal", "-shm"), ("-shm", "-wal")];
    for (absent, present) in cases {
        let scratch = Scratch::new(&format!("r243-dir-no{absent}"));
        let (original, copy) = plant_swap_fixture(scratch.path());
        std::fs::remove_file(family_path(scratch.path(), absent))
            .expect("remove the sibling this case leaves absent");
        let blocker = family_path(scratch.path(), &format!(".pre-encryption{absent}"));
        planted_directory(&blocker);
        #[cfg(unix)]
        let blocker_inode = inode(&blocker);
        let (trash, trash_calls) = recording_trash();

        let result = swap_in_encrypted_copy_reporting(&original, &copy, &trash);

        let detail = match result {
            Err(MigrationError::SwapFailed { detail }) => detail,
            other => panic!(
                "expected SwapFailed for a directory at the sidelined name of {absent}, got {other:?}"
            ),
        };
        assert_eq!(
            detail,
            format!("could not clear {}: it is a directory", blocker.display()),
            "the cause must be exactly the refusal, with no OS error text and no unwind failure ({absent})"
        );
        #[cfg(unix)]
        assert_eq!(
            inode(&blocker),
            blocker_inode,
            "the entry at the sidelined name was replaced ({absent})"
        );
        assert_planted_directory_intact(&blocker);
        assert_regular_file_holds(&original, ORIGINAL_BYTES);
        assert_nothing_at(&family_path(scratch.path(), absent));
        assert_regular_file_holds(
            &family_path(scratch.path(), present),
            sidelined_bytes(&format!(".pre-encryption{present}")),
        );
        assert_nothing_at(&family_path(scratch.path(), &format!(".pre-encryption{present}")));
        assert_nothing_at(&family_path(scratch.path(), ".pre-encryption"));
        assert_nothing_at(&copy);
        assert!(
            trash_calls.lock().unwrap().is_empty(),
            "the trash seam must not be called after a failed swap ({absent})"
        );
    }
}

/// R-243 (b). The estate has no sibling for one of `-wal` and `-shm`, and a regular file
/// with stale bytes sits at that suffix's sidelined name `<estate>.pre-encryption{suffix}`,
/// as an earlier failed swap leaves one. The other sibling stays planted. The public
/// reporting swap, called directly with a retaining seam, lands, and nothing remains at the
/// stale name afterwards: the pre-clean unlinks it although there was no sibling to move
/// onto it. Both suffixes are run. The canonical path holds the encrypted copy, and the
/// one sibling the estate had is the only one the outcome reports.
#[test]
fn no_sibling_stale_file_at_sidelined_name_is_removed_by_swap() {
    // (the suffix with no original sibling, the suffix whose sibling stays planted)
    let cases = [("-wal", "-shm"), ("-shm", "-wal")];
    for (absent, present) in cases {
        let scratch = Scratch::new(&format!("r243-stale-no{absent}"));
        let (original, copy) = plant_swap_fixture(scratch.path());
        std::fs::remove_file(family_path(scratch.path(), absent))
            .expect("remove the sibling this case leaves absent");
        let stale = family_path(scratch.path(), &format!(".pre-encryption{absent}"));
        std::fs::write(&stale, STALE_BYTES).expect("write the stale file at the sidelined name");

        let files = match swap_in_encrypted_copy_reporting(&original, &copy, &retain_trash()) {
            Ok(files) => files,
            Err(error) => panic!(
                "a stale file at the sidelined name of {absent} must be removed and the swap must land: {error}"
            ),
        };

        assert_nothing_at(&stale);
        assert_regular_file_holds(&original, COPY_BYTES);
        assert_regular_file_holds(
            &family_path(scratch.path(), &format!(".pre-encryption{present}")),
            sidelined_bytes(&format!(".pre-encryption{present}")),
        );
        let reported: Vec<&str> = files.siblings.iter().map(|s| s.suffix.as_str()).collect();
        assert_eq!(reported, vec![present], "only the sibling the estate had is reported ({absent})");
        assert_nothing_at(&copy);
    }
}

/// R-243 (c). A directory with a file inside it sits at the estate's own `-wal`, and
/// nothing sits at `<estate>.pre-encryption-wal`. Under § 5.3 step 1 that directory is a
/// sibling: it is moved, not removed. The public reporting swap, called directly with a
/// retaining seam, lands. The directory is at `<estate>.pre-encryption-wal` with its file
/// and that file's bytes, nothing is left at the estate's `-wal`, and the outcome's `siblings`
/// reports the directory as kept (no trashed URL, the sidelined path as the untrashed
/// path), then the regular `-shm` the same way. The pre-clean finds nothing at the
/// sidelined name.
#[test]
fn directory_at_estate_wal_is_moved_and_reported_kept() {
    let scratch = Scratch::new("r243-estate-wal-dir");
    let (original, copy) = plant_swap_fixture(scratch.path());
    let wal = family_path(scratch.path(), "-wal");
    std::fs::remove_file(&wal).expect("remove the regular -wal before the directory");
    planted_directory(&wal);
    let sidelined_wal = family_path(scratch.path(), ".pre-encryption-wal");
    let sidelined_shm = family_path(scratch.path(), ".pre-encryption-shm");
    assert_nothing_at(&sidelined_wal);

    let files = match swap_in_encrypted_copy_reporting(&original, &copy, &retain_trash()) {
        Ok(files) => files,
        Err(error) => panic!("a directory at the estate's -wal is a sibling and must be moved: {error}"),
    };

    assert_planted_directory_intact(&sidelined_wal);
    assert_nothing_at(&wal);
    assert_regular_file_holds(&sidelined_shm, SHM_BYTES);
    assert_regular_file_holds(&original, COPY_BYTES);
    assert_eq!(
        files.siblings,
        vec![
            SiblingOutcome {
                suffix: "-wal".to_string(),
                trashed_url: None,
                untrashed_path: Some(sidelined_wal.display().to_string()),
            },
            SiblingOutcome {
                suffix: "-shm".to_string(),
                trashed_url: None,
                untrashed_path: Some(sidelined_shm.display().to_string()),
            },
        ],
        "the retaining seam must leave both siblings reported as kept at their sidelined paths"
    );
}
