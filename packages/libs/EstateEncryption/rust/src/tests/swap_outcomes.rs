// codechi:test zut
//! The reporting swap's per-file outcomes for the retaining, refusing and moving seams (T1 to T4).

use crate::*;
use super::support::*;
use std::path::{Path, PathBuf};

// ─── The reporting swap: per-file outcomes ─────

/// T1. Retaining seam, with `-wal` and `-shm` beside the original. The swap reports
/// the aside original and both sidelined siblings as untrashed, each at its
/// sidelined path. Nothing is trashed, and the files stay where the swap put them.
#[test]
fn retaining_seam_reports_aside_and_siblings_untrashed() {
    let dir = tmp_dir("reporting-retain");
    let (original, copy) = reporting_fixture(&dir, &["-wal", "-shm"]);
    let aside = dir.join("estate.sqlite.pre-encryption");

    let files = swap_in_encrypted_copy_reporting(&original, &copy, &default_trash()).unwrap();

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
    // The canonical path holds the encrypted copy. The plaintext original and
    // both siblings sit at their aside paths, byte for byte.
    assert_eq!(std::fs::read(&original).unwrap(), COPY_BYTES);
    assert_eq!(std::fs::read(&aside).unwrap(), ORIGINAL_BYTES);
    assert_eq!(std::fs::read(sidelined(&dir, "-wal")).unwrap(), b"sibling-wal");
    assert_eq!(std::fs::read(sidelined(&dir, "-shm")).unwrap(), b"sibling-shm");
    // The swap moved each sibling out of the canonical name.
    assert!(!dir.join("estate.sqlite-wal").exists());
    assert!(!dir.join("estate.sqlite-shm").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// T2. The seam refuses the aside original and moves every other path into a
/// graveyard. The original is reported untrashed at its aside path. The seam is
/// still called for each sibling after the refusal, so both siblings are reported
/// as trashed into the graveyard, and neither sidelined path remains.
#[test]
fn throwing_aside_seam_sends_both_siblings_to_the_graveyard() {
    let dir = tmp_dir("reporting-refuse-original");
    let (original, copy) = reporting_fixture(&dir, &["-wal", "-shm"]);
    let aside = dir.join("estate.sqlite.pre-encryption");
    let graveyard = dir.join("graveyard");
    std::fs::create_dir_all(&graveyard).unwrap();
    let refused = aside.clone();
    let g = graveyard.clone();
    let trash: TrashItem = Box::new(move |p: &Path| -> std::io::Result<PathBuf> {
        if p == refused.as_path() {
            return Err(std::io::Error::other("the seam refused the aside original"));
        }
        let dest = g.join(p.file_name().unwrap());
        std::fs::rename(p, &dest)?;
        Ok(dest)
    });

    let files = swap_in_encrypted_copy_reporting(&original, &copy, &trash).unwrap();

    assert!(files.trashed_original_url.is_none());
    assert_eq!(files.untrashed_original_path, Some(aside.display().to_string()));
    assert_eq!(files.siblings.len(), 2);
    for (outcome, suffix) in files.siblings.iter().zip(["-wal", "-shm"]) {
        assert_eq!(outcome.suffix, suffix);
        assert!(outcome.untrashed_path.is_none(), "{suffix} was not trashed: {outcome:?}");
        let trashed = outcome.trashed_url.as_ref().expect("sibling reported as trashed");
        assert!(trashed.starts_with(&graveyard), "{trashed:?} is not in the graveyard");
        assert!(trashed.exists(), "{trashed:?} is not in the graveyard on disk");
        assert!(!sidelined(&dir, suffix).exists(), "{suffix} is still sidelined");
    }
    // The refused original never left the estate directory.
    assert_eq!(std::fs::read(&aside).unwrap(), ORIGINAL_BYTES);
    assert_eq!(std::fs::read(&original).unwrap(), COPY_BYTES);
    let _ = std::fs::remove_dir_all(&dir);
}

/// T3. The seam moves the aside original into a graveyard and refuses both siblings.
/// The original is reported trashed into the graveyard. Each sibling is reported
/// untrashed at its sidelined path, and its file is still there.
#[test]
fn throwing_sibling_seam_leaves_sidelined_siblings_in_place() {
    let dir = tmp_dir("reporting-refuse-siblings");
    let (original, copy) = reporting_fixture(&dir, &["-wal", "-shm"]);
    let aside = dir.join("estate.sqlite.pre-encryption");
    let graveyard = dir.join("graveyard");
    std::fs::create_dir_all(&graveyard).unwrap();
    let moves = aside.clone();
    let g = graveyard.clone();
    let trash: TrashItem = Box::new(move |p: &Path| -> std::io::Result<PathBuf> {
        if p == moves.as_path() {
            let dest = g.join(p.file_name().unwrap());
            std::fs::rename(p, &dest)?;
            return Ok(dest);
        }
        Err(std::io::Error::other("the seam refused a sibling"))
    });

    let files = swap_in_encrypted_copy_reporting(&original, &copy, &trash).unwrap();

    assert!(files.untrashed_original_path.is_none());
    let trashed = files.trashed_original_url.as_ref().expect("original reported as trashed");
    assert!(trashed.starts_with(&graveyard), "{trashed:?} is not in the graveyard");
    assert!(trashed.exists(), "{trashed:?} is not in the graveyard on disk");
    assert!(!aside.exists(), "the aside original was moved, so it is no longer at its path");
    assert_eq!(files.siblings.len(), 2);
    for (outcome, suffix) in files.siblings.iter().zip(["-wal", "-shm"]) {
        let at = sidelined(&dir, suffix);
        assert_eq!(outcome.suffix, suffix);
        assert!(outcome.trashed_url.is_none(), "{suffix} was trashed: {outcome:?}");
        assert_eq!(outcome.untrashed_path, Some(at.display().to_string()));
        assert!(at.exists(), "{suffix} must still be at its sidelined path");
    }
    assert_eq!(std::fs::read(&original).unwrap(), COPY_BYTES);
    let _ = std::fs::remove_dir_all(&dir);
}

/// T4. A seam that moves whatever it is given, with no siblings beside the original.
/// The original is reported trashed into the graveyard, and the sibling list is
/// empty: a swap with no sidelined files reports no sibling outcomes.
#[test]
fn moving_seam_with_no_siblings_reports_only_the_graveyard_original() {
    let dir = tmp_dir("reporting-move-no-siblings");
    let (original, copy) = reporting_fixture(&dir, &[]);
    let aside = dir.join("estate.sqlite.pre-encryption");
    let graveyard = dir.join("graveyard");
    std::fs::create_dir_all(&graveyard).unwrap();
    let g = graveyard.clone();
    let trash: TrashItem = Box::new(move |p: &Path| -> std::io::Result<PathBuf> {
        let dest = g.join(p.file_name().unwrap());
        std::fs::rename(p, &dest)?;
        Ok(dest)
    });

    let files = swap_in_encrypted_copy_reporting(&original, &copy, &trash).unwrap();

    assert!(files.untrashed_original_path.is_none());
    let trashed = files.trashed_original_url.as_ref().expect("original reported as trashed");
    assert!(trashed.starts_with(&graveyard), "{trashed:?} is not in the graveyard");
    assert!(trashed.exists(), "{trashed:?} is not in the graveyard on disk");
    assert!(!aside.exists(), "the aside original was moved, so it is no longer at its path");
    assert!(files.siblings.is_empty(), "{:?}", files.siblings);
    assert_eq!(std::fs::read(&original).unwrap(), COPY_BYTES);
    let _ = std::fs::remove_dir_all(&dir);
}
