// codechi:test zut
//! What `migrate` preserves and reports: sensitivity tiers, the trash seam, the swap
//! outcome, the headline-count failure and a dropped index.

use crate::*;
use super::support::*;
use crate::test_support::make_plaintext_estate;

/// Each of the four drawers stands at one of the four provenance sensitivity tiers. The tier
/// encoding is LocusKit's `Sensitivity` (Provenance.swift: normal 0, elevated 16, restricted
/// 32, secret 48, in bits 30-35 of the drawer's `provenance` integer); this crate copies it
/// here as opaque integers, `tier << 30`. Each drawer's `adjectiveBitmap` is a value a lossy
/// copy would break: a low bit, 2^53 + 1 (lost through a double), the sign bit alone and every
/// bit set. The test proves each tier's drawer keeps its tier and its bitmap through the
/// physical clone, row for row.
#[test]
fn the_four_sensitivity_tier_bitmaps_survive_the_migration() {
    let dir = tmp_dir("migrate-sensitivity-bitmaps");
    let _cleanup = TestDirectory(dir.clone());
    let estate = make_plaintext_estate(&dir, 0);
    let seeded = std::collections::BTreeMap::from([
        ("normal".to_string(), (0_i64 << 30, 1_i64)),
        ("elevated".to_string(), (16 << 30, 9_007_199_254_740_993)),
        ("restricted".to_string(), (32 << 30, i64::MIN)),
        ("secret".to_string(), (48 << 30, -1)),
    ]);
    {
        let conn = open_raw(&estate, None).unwrap();
        conn.execute_batch("ALTER TABLE drawers ADD COLUMN provenance INTEGER;").unwrap();
        for (id, (provenance, bitmap)) in &seeded {
            conn.execute(
                "INSERT INTO drawers (id, provenance, adjectiveBitmap) VALUES (?1, ?2, ?3)",
                rusqlite::params![id, provenance, bitmap],
            ).unwrap();
        }
    }
    let read_drawers = |key: Option<&[u8]>| {
        let conn = open_raw(&estate, key).unwrap();
        let mut stmt = conn.prepare("SELECT id, provenance, adjectiveBitmap FROM drawers").unwrap();
        stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, (row.get::<_, i64>(1)?, row.get::<_, i64>(2)?)))
        })
        .unwrap()
        .collect::<Result<std::collections::BTreeMap<_, _>, _>>()
        .unwrap()
    };
    let before = read_drawers(None);
    assert_eq!(before, seeded);
    let mut tiers: Vec<i64> = before.values().map(|(provenance, _)| (provenance >> 30) & 0x3F).collect();
    tiers.sort_unstable();
    assert_eq!(tiers, [0, 16, 32, 48]);

    migrate(&estate, &KEY, &DaemonControl::none(), &default_trash()).unwrap();

    let after = read_drawers(Some(&KEY));
    assert_eq!(after, before);
}

#[test]
fn a_trashing_seam_is_reported_as_trashed_not_retained() {
    let dir = tmp_dir("migrate-trash");
    let estate = make_plaintext_estate(&dir, 7);
    let graveyard = dir.join("graveyard");
    std::fs::create_dir_all(&graveyard).unwrap();
    let g = graveyard.clone();
    // A seam that moves the original elsewhere, as macOS's Trash does.
    let trash: TrashItem = Box::new(move |p: &std::path::Path| {
        let dest = g.join(p.file_name().unwrap());
        std::fs::rename(p, &dest)?;
        Ok(dest)
    });
    let (daemon, _log) = recording_daemon(false, true);

    let (_counts, outcome) = migrate(&estate, &KEY, &daemon, &trash).unwrap();

    assert!(outcome.untrashed_original_path.is_none());
    let trashed = outcome.trashed_original_url.expect("trashed path reported");
    assert!(trashed.starts_with(&graveyard));
    assert_eq!(detect_estate_file_state(&trashed), EstateFileState::Plaintext);
    let _ = std::fs::remove_dir_all(&dir);
}

/// T5. `migrate` with the retaining seam on a real plaintext estate reports the whole
/// `SwapOutcome`, including the sibling list. The export checkpoints the source,
/// so no `-wal` or `-shm` is set aside, and the list is empty. The aside original
/// is reported untrashed at its path.
#[test]
fn migrate_with_retaining_seam_reports_aside_and_no_siblings() {
    let dir = tmp_dir("migrate-siblings");
    let estate = make_plaintext_estate(&dir, 20);
    let (daemon, _log) = recording_daemon(false, true);

    let (counts, outcome) = migrate(&estate, &KEY, &daemon, &default_trash()).unwrap();

    assert_eq!(counts.drawers, 20);
    assert_eq!(
        outcome,
        SwapOutcome {
            daemon_was_running: false,
            daemon_restarted: false,
            trashed_original_url: None,
            untrashed_original_path: Some(
                dir.join("estate.sqlite.pre-encryption").display().to_string()
            ),
            siblings: vec![],
        }
    );
    // The canonical path holds ciphertext. The retained original is still a
    // complete plaintext estate.
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Ciphertext);
    assert_eq!(verification_counts(&estate, Some(&KEY)).unwrap().drawers, 20);
    assert_eq!(
        detect_estate_file_state(&dir.join("estate.sqlite.pre-encryption")),
        EstateFileState::Plaintext
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// `migrate` runs the same export and verification as the headline-count test in
/// `export_verify_swap` (`a_headline_count_read_error_deletes_the_copy`). When the
/// count read fails inside it, the working copy must not survive the failed run, the estate stays plaintext at its own path with its bytes unchanged, and the
/// daemon is left as it was (this seam reports it not running, so it is never stopped).
#[test]
fn migrate_leaves_no_encrypting_copy_when_the_headline_count_read_fails() {
    let dir = tmp_dir("migrate-headline-count");
    let estate = make_estate_without_recall_trace(&dir);
    let before = std::fs::read(&estate).unwrap();
    let (daemon, log) = recording_daemon(false, true);

    let err = migrate(&estate, &KEY, &daemon, &default_trash()).unwrap_err();

    assert!(
        matches!(&err, MigrationError::Sqlite { step, .. } if step == "count recall_trace"),
        "the count of recall_trace must fail, got {err:?}"
    );
    let copy = sibling(&estate, ".encrypting");
    assert!(
        std::fs::symlink_metadata(&copy).is_err(),
        "no .encrypting copy may survive a failed migrate"
    );
    for suffix in ["-wal", "-shm", "-journal"] {
        assert!(
            std::fs::symlink_metadata(sibling(&copy, suffix)).is_err(),
            "no {suffix} sibling of the .encrypting copy may survive a failed migrate"
        );
    }
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Plaintext);
    assert_eq!(std::fs::read(&estate).unwrap(), before, "the estate keeps its bytes at its path");
    let seen = log.lock().unwrap().clone();
    assert!(
        !seen.contains(&"stop") && !seen.contains(&"start"),
        "a daemon that is not running is never stopped or started, got {seen:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A conversion that loses an index preserves every row and every count, and
/// changes retrieval. Only the schema-object comparison sees it.
#[test]
fn a_dropped_index_fails_verification() {
    let dir = tmp_dir("dropped-index");
    let estate = make_plaintext_estate(&dir, 20);

    // Give the source an index, then export a copy and drop it from the copy.
    {
        let conn = sqlite_open_v2(&estate, rusqlite::OpenFlags::default())
            .expect("SQLite initialization succeeds")
            .unwrap();
        conn.execute_batch("CREATE INDEX idx_drawers_probe ON drawers(id);").unwrap();
    }
    let copy = dir.join("estate.sqlite.encrypting");
    export_encrypted_copy(&estate, &copy, &KEY).unwrap();

    // The faithful copy verifies.
    assert!(verify_encrypted_copy(&estate, &copy, &KEY).is_ok());

    // Re-export onto a clean destination, then drop the index from the copy
    // only. The export refuses a destination that already holds tables, which
    // is itself the right behaviour — it just has to be respected here.
    remove_database(&copy);
    export_encrypted_copy(&estate, &copy, &KEY).unwrap();
    {
        let conn = open_raw(&copy, Some(&KEY)).unwrap();
        conn.execute_batch("DROP INDEX idx_drawers_probe;").unwrap();
    }
    let err = verify_encrypted_copy(&estate, &copy, &KEY).unwrap_err();
    assert!(
        matches!(err, MigrationError::VerificationFailed { .. }),
        "a dropped index must fail verification, got {err:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
