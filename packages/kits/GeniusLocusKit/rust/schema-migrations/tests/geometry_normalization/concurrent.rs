// codechi:test rit
use persistence_kit::encryption::sqlite_open_v2;
use rusqlite::OpenFlags;
use std::fs;
use std::path::PathBuf;

use crate::scratch;

use super::support::{geo_test_owner, make_raw_reserve_estate, read_reserve_bytes};

// MARK: - Concurrent normalization

/// Distinct estates normalize independently when run at once, and a key-backed estate's
/// skip is scoped to its own directory.
///
/// Each iteration builds `PLAIN_ESTATES` reserve=12 estates and one key-backed estate, each
/// in its own scratch directory, then starts all nine `run_geometry_normalization` calls
/// together on a barrier. Every plaintext estate must come out normalized: reserve 0,
/// owner-only mode, all its rows, and no sibling file left beside it. The key-backed estate
/// must be skipped and keep reserve 12.
///
/// The test takes no lock. Each estate, its sibling and its `db.key` live in that
/// estate's own directory, so no two calls share a path.
#[test]
fn concurrent_estates_normalize_independently() {
    const PLAIN_ESTATES: usize = 8;
    const ROWS: usize = 5;
    // One barrier round exercises all nine overlapping calls without repeating the scenario.
    const ITERATIONS: usize = 1;
    let estate_count = PLAIN_ESTATES + 1;
    let key_index = PLAIN_ESTATES;

    for iteration in 0..ITERATIONS {
        // One scratch directory per estate. The guards live to the end of the iteration,
        // so every directory is deleted on pass and on panic.
        let dirs: Vec<scratch::ScratchDir> = (0..estate_count)
            .map(|index| scratch::ScratchDir::new(&format!("geo-conc-{iteration}-{index}")))
            .collect();
        let paths: Vec<PathBuf> = dirs.iter().map(|dir| dir.join("estate.sqlite3")).collect();
        // Normalization replaces each file, so every iteration builds fresh reserve=12 estates.
        for (index, path) in paths.iter().enumerate() {
            make_raw_reserve_estate(path, ROWS, &geo_test_owner()).unwrap_or_else(|e| {
                panic!("iteration {iteration}, estate {index}: make_raw_reserve_estate failed: {e}")
            });
        }
        // The key-backed estate: a db.key sibling in its own directory marks it as key-backed.
        fs::write(dirs[key_index].join("db.key"), b"sentinel").unwrap_or_else(|e| {
            panic!("iteration {iteration}, estate {key_index}: write db.key failed: {e}")
        });

        // The barrier releases all nine calls together, so the calls start together and their work can overlap.
        let barrier = std::sync::Barrier::new(estate_count);
        let results = std::thread::scope(|scope| {
            let handles: Vec<_> = paths
                .iter()
                .map(|path| {
                    let barrier = &barrier;
                    scope.spawn(move || {
                        barrier.wait();
                        genius_locus_kit_migrations::run_geometry_normalization(path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()))
                    })
                })
                .collect();
            handles
                .into_iter()
                .enumerate()
                .map(|(index, handle)| {
                    handle.join().unwrap_or_else(|_| {
                        panic!("iteration {iteration}, estate {index}: normalization thread panicked")
                    })
                })
                .collect::<Vec<_>>()
        });

        // Assertions run on the test thread, after every call has returned.
        for (index, result) in results.iter().enumerate() {
            let report = result.as_ref().unwrap_or_else(|e| {
                panic!("iteration {iteration}, estate {index}: run_geometry_normalization failed: {e:?}")
            });
            let path = &paths[index];
            if index == key_index {
                assert!(
                    !report.normalized,
                    "iteration {iteration}, estate {index} (key-backed): must not be normalized"
                );
                assert_eq!(
                    read_reserve_bytes(path),
                    Some(12),
                    "iteration {iteration}, estate {index} (key-backed): reserve must stay 12"
                );
                continue;
            }
            assert!(
                report.normalized,
                "iteration {iteration}, estate {index}: must report normalized=true"
            );
            assert_eq!(
                report.reserve_bytes_before, 12,
                "iteration {iteration}, estate {index}: reserve before must be 12"
            );
            assert_eq!(
                read_reserve_bytes(path),
                Some(0),
                "iteration {iteration}, estate {index}: reserve after must be 0"
            );
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = fs::metadata(path)
                    .expect("canonical file must exist after normalization")
                    .permissions()
                    .mode();
                assert_eq!(
                    mode & 0o777,
                    0o600,
                    "iteration {iteration}, estate {index}: canonical file must have mode 0o600"
                );
            }
            let sibling = dirs[index].join("estate.geo_normalize_tmp.sqlite3");
            assert!(
                !sibling.exists(),
                "iteration {iteration}, estate {index}: sibling {} must not remain",
                sibling.display()
            );
            let conn = sqlite_open_v2(path, OpenFlags::default())
                .expect("SQLite initialisation refused")
                .unwrap_or_else(|e| {
                    panic!("iteration {iteration}, estate {index}: open normalized file failed: {e}")
                });
            let count: i64 = conn
                .query_row("SELECT COUNT(*) FROM fixture_rows", [], |r| r.get(0))
                .unwrap_or_else(|e| {
                    panic!("iteration {iteration}, estate {index}: count rows failed: {e}")
                });
            assert_eq!(
                usize::try_from(count).expect("row count is non-negative"),
                ROWS,
                "iteration {iteration}, estate {index}: all rows must survive normalization"
            );
        }
    }
}
