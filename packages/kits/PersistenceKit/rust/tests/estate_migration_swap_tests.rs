// codechi:test rit
//! Tests for `estate_migration::swap_in_encrypted_copy`: the kit's swap reports
//! the plaintext original it retained AND every sidelined `-wal` / `-shm`
//! sibling, each where it still sits.
//!
//! The swap is file work only (it never opens either database), so the
//! fixtures are plain files with known bytes.
//!
//! Rust only: the swap wrapper exists only in this port.

use std::path::{Path, PathBuf};

use persistence_kit::estate_migration::{swap_in_encrypted_copy, LegacySwap, SiblingOutcome};

use crate::common;

use common::ScratchDir;

const ORIGINAL_BYTES: &[u8] = b"plaintext original";
const COPY_BYTES: &[u8] = b"encrypted copy";

/// `estate.sqlite` (the plaintext original), `estate.sqlite.encrypting` (the
/// verified copy) and one file per requested sibling suffix beside the original.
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

/// With `-wal` and `-shm` beside the original, the swap reports the retained
/// original and both siblings, `-wal` before `-shm`, each untrashed at its
/// sidelined path. Those are plaintext files the caller must surface, so the
/// report has to name every one of them.
#[test]
fn swap_reports_retained_original_and_both_sidelined_siblings() {
    let scratch = ScratchDir::new("pk-estate-migration-swap-both-siblings");
    let dir = scratch.path();
    let (original, copy) = fixture(dir, &["-wal", "-shm"]);
    let aside = dir.join("estate.sqlite.pre-encryption");

    let swap = swap_in_encrypted_copy(&original, &copy).unwrap();

    assert_eq!(
        swap,
        LegacySwap {
            retained_original: aside.clone(),
            siblings: vec![
                SiblingOutcome {
                    suffix: "-wal".into(),
                    trashed_url: None,
                    untrashed_path: Some(sidelined(dir, "-wal").display().to_string()),
                },
                SiblingOutcome {
                    suffix: "-shm".into(),
                    trashed_url: None,
                    untrashed_path: Some(sidelined(dir, "-shm").display().to_string()),
                },
            ],
        }
    );
    // The encrypted copy is on the canonical path; the original and both
    // siblings are byte for byte where the report says they are.
    assert_eq!(std::fs::read(&original).unwrap(), COPY_BYTES);
    assert_eq!(std::fs::read(&swap.retained_original).unwrap(), ORIGINAL_BYTES);
    for sibling in &swap.siblings {
        let path = sibling.untrashed_path.as_deref().unwrap();
        assert_eq!(
            std::fs::read(path).unwrap(),
            format!("sibling{}", sibling.suffix).as_bytes()
        );
    }
    assert!(!dir.join("estate.sqlite-wal").exists());
    assert!(!dir.join("estate.sqlite-shm").exists());
}

/// With no sibling beside the original, the report carries the retained
/// original and an empty sibling list.
#[test]
fn swap_without_siblings_reports_an_empty_sibling_list() {
    let scratch = ScratchDir::new("pk-estate-migration-swap-no-siblings");
    let dir = scratch.path();
    let (original, copy) = fixture(dir, &[]);

    let swap = swap_in_encrypted_copy(&original, &copy).unwrap();

    assert_eq!(
        swap,
        LegacySwap {
            retained_original: dir.join("estate.sqlite.pre-encryption"),
            siblings: Vec::new(),
        }
    );
    assert_eq!(std::fs::read(&original).unwrap(), COPY_BYTES);
}
