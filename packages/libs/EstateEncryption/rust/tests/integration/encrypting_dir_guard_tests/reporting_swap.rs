//! W1 to W3 (R-213): the reporting swap, called directly with no SQLite, keeps a
//! directory at a swap name, removes a regular file there, and unlinks a link there.

use super::support::{
    assert_planted_directory_intact, assert_regular_file_holds, family_path, plant_swap_fixture,
    planted_directory, recording_trash, retain_trash, sidelined_bytes, COPY_BYTES,
    ORIGINAL_BYTES, SHM_BYTES, STALE_BYTES, SWAP_SUFFIXES, WAL_BYTES,
};
#[cfg(unix)]
use crate::test_support::inode;
use crate::test_support::{entry_names, Scratch};
use estate_encryption::*;

/// W1. The reporting swap, called directly with no SQLite, fails when a directory sits at
/// a swap name, and keeps that directory. Each shape is run in turn with the `-wal` and `-shm`
/// siblings planted. The first three shapes leave the siblings regular. The last two make
/// the `-wal` or `-shm` sibling a directory with an inner file, and leave an empty directory
/// at its sidelined name: `rename(2)` would accept that directory onto the empty one, so the
/// swap must refuse before the move. The sidelined-name pre-clean refuses a directory at
/// `<estate>.pre-encryption-wal` or `-shm` before it probes the sibling, with the cause
/// `could not clear <sidelined>: it is a directory` (R-243), and the aside name fails at the
/// link with `could not link the original aside:`. The detail starts with the step that
/// failed, and does not say the unwind failed to complete. The swap name keeps its inode and
/// contents, the canonical path still holds the original's bytes, each sibling sits at its
/// own name with its own bytes, the encrypted copy is removed, and the trash seam is never
/// called. The same refusal with no original sibling is the first R-243 test, in
/// no_sibling_preclean.rs.
#[test]
fn w1_directory_at_swap_name_fails_the_reporting_swap_and_is_kept() {
    // (swap name, whether the directory planted there is empty, the sibling that is a
    // directory with an inner file or nothing).
    let shapes: [(&str, bool, Option<&str>); 5] = [
        (".pre-encryption", false, None),
        (".pre-encryption-wal", false, None),
        (".pre-encryption-shm", false, None),
        (".pre-encryption-wal", true, Some("-wal")),
        (".pre-encryption-shm", true, Some("-shm")),
    ];
    for (suffix, empty_target, directory_sibling) in shapes {
        let tag = format!(
            "w1-{}-{}",
            suffix.trim_start_matches('.'),
            if empty_target { "empty" } else { "full" }
        );
        let scratch = Scratch::new(&tag);
        let (original, copy) = plant_swap_fixture(scratch.path());
        if let Some(sibling) = directory_sibling {
            // The sidelining move carries a directory with an inner file, not a regular file.
            let path = family_path(scratch.path(), sibling);
            std::fs::remove_file(&path).expect("remove the regular sibling before the directory");
            planted_directory(&path);
        }
        let blocker = family_path(scratch.path(), suffix);
        if empty_target {
            std::fs::create_dir(&blocker).expect("create the empty directory at the swap name");
        } else {
            planted_directory(&blocker);
        }
        #[cfg(unix)]
        let blocker_inode = inode(&blocker);
        let (trash, trash_calls) = recording_trash();

        let result = swap_in_encrypted_copy_reporting(&original, &copy, &trash);

        let detail = match result {
            Err(MigrationError::SwapFailed { detail }) => detail,
            other => panic!(
                "expected SwapFailed at {suffix} (empty target: {empty_target}), got {other:?}"
            ),
        };
        let expected_prefix = match suffix {
            ".pre-encryption" => "could not link the original aside:".to_string(),
            _ => format!("could not clear {}: it is a directory", blocker.display()),
        };
        assert!(
            detail.starts_with(expected_prefix.as_str()),
            "the detail must name the step that failed ({suffix}): {detail}"
        );
        assert!(
            !detail.contains("the unwind did not complete"),
            "the unwind must complete ({suffix}): {detail}"
        );
        if suffix != ".pre-encryption" {
            assert_eq!(
                detail, expected_prefix,
                "the cause for a directory at {suffix} carries more than the pinned text: {detail}"
            );
        }
        #[cfg(unix)]
        assert_eq!(
            inode(&blocker),
            blocker_inode,
            "the entry at the swap name was replaced ({suffix}, empty target: {empty_target})"
        );
        if empty_target {
            assert!(
                entry_names(&blocker).is_empty(),
                "the empty directory at the swap name was filled ({suffix})"
            );
            assert!(
                std::fs::symlink_metadata(&blocker)
                    .expect("lstat the empty directory")
                    .is_dir(),
                "the empty directory at the swap name must still be a directory ({suffix})"
            );
        } else {
            assert_planted_directory_intact(&blocker);
        }
        assert_regular_file_holds(&original, ORIGINAL_BYTES);
        for (sibling, bytes) in [("-wal", WAL_BYTES), ("-shm", SHM_BYTES)] {
            let path = family_path(scratch.path(), sibling);
            if directory_sibling == Some(sibling) {
                assert_planted_directory_intact(&path);
            } else {
                assert_regular_file_holds(&path, bytes);
            }
        }
        assert!(
            std::fs::symlink_metadata(&copy).is_err(),
            "the encrypted copy must be removed by the unwind ({suffix})"
        );
        assert!(
            trash_calls.lock().unwrap().is_empty(),
            "the trash seam must not be called after a failed swap ({suffix})"
        );
    }
}

/// W2. A regular file with stale bytes at a swap name is removed by the swap's pre-clean,
/// and the swap lands. The canonical path holds the encrypted copy. The entry at the
/// swap name holds the plaintext original for `<estate>.pre-encryption`, and the `-wal`
/// or `-shm` sibling for the other two names, with its own bytes.
#[test]
fn w2_regular_file_at_swap_name_is_removed_and_the_swap_lands() {
    for suffix in SWAP_SUFFIXES {
        let scratch = Scratch::new(&format!("w2-{}", suffix.trim_start_matches('.')));
        let (original, copy) = plant_swap_fixture(scratch.path());
        std::fs::write(family_path(scratch.path(), suffix), STALE_BYTES)
            .expect("write the stale file at the swap name");

        if let Err(error) = swap_in_encrypted_copy_reporting(&original, &copy, &retain_trash()) {
            panic!("a regular file at {suffix} must be removed and the swap must land: {error}");
        }

        assert_regular_file_holds(&original, COPY_BYTES);
        assert_regular_file_holds(&family_path(scratch.path(), suffix), sidelined_bytes(suffix));
        assert!(
            std::fs::symlink_metadata(&copy).is_err(),
            "the encrypted copy must have moved onto the canonical path ({suffix})"
        );
    }
}

/// W3 (unix). A symbolic link at a swap name, pointing at a real directory, is unlinked
/// and never followed. The swap lands. The directory and its file are intact, and the swap
/// name is now a regular file, not a link, holding the bytes its move put there.
#[cfg(unix)]
#[test]
fn w3_symlink_to_directory_at_swap_name_is_unlinked_not_followed() {
    for suffix in SWAP_SUFFIXES {
        let scratch = Scratch::new(&format!("w3-{}", suffix.trim_start_matches('.')));
        let (original, copy) = plant_swap_fixture(scratch.path());
        let target = scratch.path().join("outside");
        planted_directory(&target);
        let link = family_path(scratch.path(), suffix);
        std::os::unix::fs::symlink(&target, &link).expect("link the swap name");

        if let Err(error) = swap_in_encrypted_copy_reporting(&original, &copy, &retain_trash()) {
            panic!("a symbolic link at {suffix} must be unlinked and the swap must land: {error}");
        }

        assert_planted_directory_intact(&target);
        assert_regular_file_holds(&link, sidelined_bytes(suffix));
        assert_regular_file_holds(&original, COPY_BYTES);
    }
}
