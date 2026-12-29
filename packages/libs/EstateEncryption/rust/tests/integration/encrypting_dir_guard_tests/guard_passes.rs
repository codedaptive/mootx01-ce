//! T7, T8 and the Extra vector: entries the early guard does not refuse. A stale regular
//! copy is cleared, a directory at a staging `-wal` or `-shm` reaches the export's
//! refusal, and a link at the copy name is unlinked.

use super::support::{assert_planted_directory_intact, planted_directory, KEY};
use crate::test_support::{entry_names, make_plaintext_estate, Scratch};
use estate_encryption::*;

/// T7. A regular file at `<estate>.encrypting` is a stale copy from an interrupted run.
/// The guard does not refuse it: `migrate` removes it and completes. The canonical
/// estate then holds the ciphertext, and no working copy is left beside it.
#[test]
fn t07_regular_stale_copy_is_cleared_and_migration_succeeds() {
    let scratch = Scratch::new("t7-stale-file");
    let estate = make_plaintext_estate(scratch.path(), 20);
    let copy = scratch.path().join("estate.sqlite.encrypting");
    std::fs::write(&copy, b"stale bytes from an interrupted run").expect("write the stale copy");

    let (counts, _outcome) = migrate(&estate, &KEY, &DaemonControl::none(), &default_trash())
        .expect("a regular stale copy must not block migrate");

    assert_eq!(counts.drawers, 20);
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Ciphertext);
    assert_eq!(
        verification_counts(&estate, Some(&KEY))
            .expect("the new estate opens with the key")
            .drawers,
        20
    );
    assert!(
        std::fs::symlink_metadata(&copy).is_err(),
        "no working copy may be left beside the estate"
    );
}

/// T8. A directory at `<estate>.encrypting-wal` or `<estate>.encrypting-shm` is not
/// removed by `migrate`. The export refuses the destination family before it creates
/// anything, with the attach error "the destination already exists". The directory and
/// its file are intact, the estate's bytes are unchanged, and the directory's listing is
/// unchanged. The early guard checks only the `.encrypting` and `.encrypting-journal`
/// names, so these two names reach the export.
#[test]
fn t08_directory_at_staging_sibling_refuses_export_and_is_kept() {
    let scratch = Scratch::new("t8-wal-shm-dir");
    for suffix in ["-wal", "-shm"] {
        let work = scratch.path().join(suffix.trim_start_matches('-'));
        std::fs::create_dir(&work).expect("create the work directory");
        let estate = make_plaintext_estate(&work, 20);
        let sidelined = work.join(format!("estate.sqlite.encrypting{suffix}"));
        planted_directory(&sidelined);
        let estate_bytes = std::fs::read(&estate).expect("read the estate");
        let listing_before = entry_names(&work);

        let err = migrate(&estate, &KEY, &DaemonControl::none(), &default_trash())
            .expect_err("a directory at the sibling must refuse the export");

        assert_eq!(
            err,
            MigrationError::Sqlite {
                step: "attach".into(),
                detail: "the destination already exists".into(),
            },
            "the refusal must be the export's destination-exists error ({suffix})"
        );
        assert_planted_directory_intact(&sidelined);
        assert_eq!(
            std::fs::read(&estate).expect("read the estate"),
            estate_bytes,
            "the estate's bytes must not change ({suffix})"
        );
        assert_eq!(
            entry_names(&work),
            listing_before,
            "the directory's entries must not change ({suffix})"
        );
    }
}

/// Extra vector, beyond T1 to T8, the same as the Swift port's Extra case. A symbolic
/// link at `<estate>.encrypting` that points at a real directory is not a directory for
/// the guard, because the check is an lstat and does not follow the link. So `migrate`
/// does not refuse it. The removal unlinks the link, the export and swap then succeed,
/// and the directory the link pointed at keeps its file, since nothing follows the link.
#[cfg(unix)]
#[test]
fn symlink_to_directory_at_encrypting_is_unlinked_not_refused() {
    let scratch = Scratch::new("extra-symlink-to-dir");
    let estate = make_plaintext_estate(scratch.path(), 20);
    let target = scratch.path().join("elsewhere");
    planted_directory(&target);
    let copy = scratch.path().join("estate.sqlite.encrypting");
    std::os::unix::fs::symlink(&target, &copy).expect("link the copy path");
    let aside = scratch.path().join("estate.sqlite.pre-encryption");

    let (counts, outcome) = migrate(&estate, &KEY, &DaemonControl::none(), &default_trash())
        .expect("a symbolic link to a directory must not block migrate");

    assert_eq!(counts.drawers, 20);
    assert_eq!(
        outcome.untrashed_original_path,
        Some(aside.display().to_string()),
        "the plaintext original must be retained at the aside path"
    );
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Ciphertext);
    assert_planted_directory_intact(&target);
    assert!(
        std::fs::symlink_metadata(&copy).is_err(),
        "no .encrypting entry may be left after the swap"
    );
}
