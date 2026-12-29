//! T9 to T11 (R-213): `migrate` refuses a directory at a swap name, names the first
//! directory among the five names, and does not refuse a link at a swap name.

use super::support::{
    assert_directory_refusal, assert_planted_directory_intact, directory_refusal_text,
    family_path, planted_directory, recording_daemon, retain_trash, KEY, SWAP_SUFFIXES,
};
use crate::test_support::{entry_names, make_plaintext_estate, Scratch};
use estate_encryption::*;

/// T9. A directory at `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or
/// `<estate>.pre-encryption-shm` makes `migrate` refuse with `EncryptingPathIsDirectory`
/// naming that directory, before anything changes. The estate has no `-wal` or `-shm`
/// sibling, so the refusal comes from the swap-name check and not from a sibling move.
/// The Display text is the M-4 line for that path. The directory and its file are
/// intact, the estate's bytes and the parent's entries are unchanged, no `.encrypting`
/// entry is left, and the daemon is never queried, stopped or started.
#[test]
fn t09_directory_at_swap_name_refuses_and_is_kept() {
    for suffix in SWAP_SUFFIXES {
        let scratch = Scratch::new(&format!("t09-{}", suffix.trim_start_matches('.')));
        let estate = make_plaintext_estate(scratch.path(), 20);
        let blocker = family_path(scratch.path(), suffix);
        planted_directory(&blocker);
        let estate_bytes = std::fs::read(&estate).expect("read the estate");
        let listing_before = entry_names(scratch.path());
        let (daemon, log) = recording_daemon();

        let result = migrate(&estate, &KEY, &daemon, &retain_trash());
        let message = match &result {
            Err(error) => error.to_string(),
            Ok(_) => String::new(),
        };

        assert_directory_refusal(result, &blocker);
        assert_eq!(
            message,
            directory_refusal_text(&blocker),
            "the Display text must be the M-4 line for the directory at {suffix}"
        );
        assert_planted_directory_intact(&blocker);
        assert_eq!(
            entry_names(scratch.path()),
            listing_before,
            "the parent's entries must not change ({suffix})"
        );
        assert_eq!(
            std::fs::read(&estate).expect("read the estate"),
            estate_bytes,
            "the estate's bytes must not change ({suffix})"
        );
        assert!(
            std::fs::symlink_metadata(family_path(scratch.path(), ".encrypting")).is_err(),
            "no .encrypting entry may be left ({suffix})"
        );
        let seen = log.lock().unwrap().clone();
        assert!(
            seen.is_empty(),
            "the daemon must not be queried, stopped or started ({suffix}): {seen:?}"
        );
    }
}

/// T10. Directories at several of the five names: `migrate` refuses with the first of
/// them in check order, which is `<estate>.encrypting`, `<estate>.encrypting-journal`,
/// `<estate>.pre-encryption`, `<estate>.pre-encryption-wal`, then
/// `<estate>.pre-encryption-shm`. Every planted directory is left intact, and the
/// estate's bytes and the daemon are untouched. The four cases plant different subsets of
/// the five names, so each expected name is the first planted one in that order.
#[test]
fn t10_first_directory_among_the_five_names_is_named() {
    // Each case: the names that hold a directory, and the name the refusal must carry.
    let cases: [(&[&str], &str); 4] = [
        (
            &[
                ".encrypting",
                ".encrypting-journal",
                ".pre-encryption",
                ".pre-encryption-wal",
                ".pre-encryption-shm",
            ],
            ".encrypting",
        ),
        (&[".encrypting-journal", ".pre-encryption"], ".encrypting-journal"),
        (&[".pre-encryption", ".pre-encryption-shm"], ".pre-encryption"),
        (&[".pre-encryption-wal", ".pre-encryption-shm"], ".pre-encryption-wal"),
    ];
    for (index, (planted, first)) in cases.into_iter().enumerate() {
        let scratch = Scratch::new(&format!("t10-case{index}"));
        let estate = make_plaintext_estate(scratch.path(), 20);
        for &suffix in planted {
            planted_directory(&family_path(scratch.path(), suffix));
        }
        let estate_bytes = std::fs::read(&estate).expect("read the estate");
        let (daemon, log) = recording_daemon();

        let result = migrate(&estate, &KEY, &daemon, &retain_trash());

        assert_directory_refusal(result, &family_path(scratch.path(), first));
        for &suffix in planted {
            assert_planted_directory_intact(&family_path(scratch.path(), suffix));
        }
        assert_eq!(
            std::fs::read(&estate).expect("read the estate"),
            estate_bytes,
            "the estate's bytes must not change (case {index}, first {first})"
        );
        let seen = log.lock().unwrap().clone();
        assert!(
            seen.is_empty(),
            "the daemon must not be queried, stopped or started (case {index}): {seen:?}"
        );
    }
}

/// T11 (unix). A symbolic link at a swap name that points at a real directory is not a
/// directory for the M-4 check, which is an lstat. So `migrate` does not refuse it. The swap
/// unlinks the link where it reaches the name, and the export and swap then succeed. It
/// reaches `<estate>.pre-encryption` on every swap, and step 1 reaches each sidelined name
/// whether or not the original has that sibling (R-243), so a link at any of the three names
/// is unlinked, never followed. This vector plants no `-wal` or `-shm`, so nothing replaces
/// a link at a sidelined name, and the link is gone. The directory the link pointed at keeps
/// its file, because nothing follows the link. The directory sits beside the estate, outside
/// the estate's family of names.
#[cfg(unix)]
#[test]
fn t11_symlink_to_directory_at_swap_name_is_not_refused() {
    for suffix in SWAP_SUFFIXES {
        let scratch = Scratch::new(&format!("t11-{}", suffix.trim_start_matches('.')));
        let estate = make_plaintext_estate(scratch.path(), 20);
        let target = scratch.path().join("outside");
        planted_directory(&target);
        let link = family_path(scratch.path(), suffix);
        std::os::unix::fs::symlink(&target, &link).expect("link the swap name");

        let (counts, _outcome) = migrate(&estate, &KEY, &DaemonControl::none(), &retain_trash())
            .unwrap_or_else(|error| {
                panic!("a symbolic link at {suffix} to a directory must not block migrate: {error}")
            });

        assert_eq!(counts.drawers, 20, "the migration must verify every drawer ({suffix})");
        assert_eq!(
            detect_estate_file_state(&estate),
            EstateFileState::Ciphertext,
            "the estate must be ciphertext after the swap ({suffix})"
        );
        assert_planted_directory_intact(&target);
    }
}
