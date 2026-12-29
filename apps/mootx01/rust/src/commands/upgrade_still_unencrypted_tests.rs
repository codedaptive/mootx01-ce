// codechi:test rit
//! The `Also STILL UNENCRYPTED` lines `mootx01 upgrade` prints after the
//! encryption swap, one per `-wal` / `-shm` sibling the swap sidelined.
//!
//! The swap is file work only, so these tests run the real reporting swap
//! through the same `persistence_kit::estate_migration` wrapper the upgrade calls, on
//! plain files in a temporary directory. The default trash seam retains, so
//! every sibling is reported untrashed at its sidelined path. A trashed sibling
//! is built by hand, because the retaining seam never trashes one.

use std::path::{Path, PathBuf};

use persistence_kit::estate_migration::{self as migration, SiblingOutcome};

use super::still_unencrypted_sibling_lines;

const ORIGINAL_BYTES: &[u8] = b"plaintext original";
const COPY_BYTES: &[u8] = b"encrypted copy";

/// `estate.sqlite` (the plaintext original), `estate.sqlite.encrypting` (the
/// verified copy), and one plaintext sibling per suffix beside the original.
fn fixture(dir: &Path, siblings: &[&str]) -> (PathBuf, PathBuf) {
    let original = dir.join("estate.sqlite");
    let copy = dir.join("estate.sqlite.encrypting");
    std::fs::write(&original, ORIGINAL_BYTES).unwrap();
    std::fs::write(&copy, COPY_BYTES).unwrap();
    for suffix in siblings {
        std::fs::write(dir.join(format!("estate.sqlite{suffix}")), format!("sibling{suffix}"))
            .unwrap();
    }
    (original, copy)
}

/// Where the swap sets a sibling aside: its suffix appended to the aside name
/// `estate.sqlite.pre-encryption`.
fn sidelined(dir: &Path, suffix: &str) -> PathBuf {
    dir.join(format!("estate.sqlite.pre-encryption{suffix}"))
}

/// The full line the upgrade prints for a sibling at `path`.
fn line(path: &Path) -> String {
    format!("    Also STILL UNENCRYPTED: {}", path.display())
}

/// With `-wal` and `-shm` beside the original, the swap keeps both, and the
/// renderer prints one line per sibling, `-wal` before `-shm`, each naming the
/// sidelined path the file still sits at.
#[test]
fn kept_wal_and_shm_each_print_a_line_in_wal_then_shm_order() {
    let dir = tempfile::TempDir::new().unwrap();
    let (original, copy) = fixture(dir.path(), &["-wal", "-shm"]);

    let swap = migration::swap_in_encrypted_copy(&original, &copy).unwrap();

    assert_eq!(
        still_unencrypted_sibling_lines(&swap.siblings),
        vec![line(&sidelined(dir.path(), "-wal")), line(&sidelined(dir.path(), "-shm"))]
    );
    // Each named path is a live plaintext file, so the line points at something
    // the user can actually delete.
    assert_eq!(std::fs::read(sidelined(dir.path(), "-wal")).unwrap(), b"sibling-wal");
    assert_eq!(std::fs::read(sidelined(dir.path(), "-shm")).unwrap(), b"sibling-shm");
}

/// With no sibling beside the original, the swap reports an empty list and the
/// renderer prints nothing.
#[test]
fn no_siblings_print_no_lines() {
    let dir = tempfile::TempDir::new().unwrap();
    let (original, copy) = fixture(dir.path(), &[]);

    let swap = migration::swap_in_encrypted_copy(&original, &copy).unwrap();

    assert!(still_unencrypted_sibling_lines(&swap.siblings).is_empty());
}

/// A sibling the trash seam moved is reported at its trashed location, since
/// that is where the plaintext file now is.
#[test]
fn a_trashed_sibling_prints_its_trashed_location() {
    let trashed = PathBuf::from("/graveyard/estate.sqlite.pre-encryption-wal");
    let siblings = vec![SiblingOutcome {
        suffix: "-wal".into(),
        trashed_url: Some(trashed.clone()),
        untrashed_path: None,
    }];

    assert_eq!(still_unencrypted_sibling_lines(&siblings), vec![line(&trashed)]);
}

/// A sibling with neither path set has no location to name, so it prints no
/// line. The swap never produces one, but the renderer does not guess.
#[test]
fn a_sibling_with_neither_path_prints_no_line() {
    let siblings = vec![SiblingOutcome {
        suffix: "-shm".into(),
        trashed_url: None,
        untrashed_path: None,
    }];

    assert!(still_unencrypted_sibling_lines(&siblings).is_empty());
}
