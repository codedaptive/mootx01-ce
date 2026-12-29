// The geometry normalization run: detects foreign geometry and repairs it through a sibling file.
// Held whole past 150 lines: the ten repair steps share one destination connection and one cleanup path.

use persistence_kit::encryption::sqlite_open_v2;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use rusqlite::OpenFlags;
use std::fs;
use std::path::Path;
use std::time::Instant;

use super::copy_schema_and_data::copy_schema_and_data;
use super::read_reserve_bytes::read_reserve_bytes;
#[cfg(test)]
use super::test_hook::{fire_test_hook, TestHookStage, DESTINATION_OPEN_SEAM};
use super::{GeometryNormalizationError, GeometryNormalizationReport};

/// SQL single-quote-escape a file path for ATTACH … AS … syntax.
fn sql_path(path: &str) -> String {
    format!("'{}'", path.replace('\'', "''"))
}

pub fn run_geometry_normalization(
    path: &Path,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<GeometryNormalizationReport, GeometryNormalizationError> {
    require_schema_upgrade_admission(admission).map_err(GeometryNormalizationError::NotAdmitted)?;
    let started = Instant::now();

    let reserve = read_reserve_bytes(path);
    if reserve == 0 {
        return Ok(GeometryNormalizationReport::no_op());
    }

    // Skip key-backed (whole-file encrypted) estates. Their reserved bytes are
    // SQLCipher's per-page IV space; zeroing them would corrupt every page.
    // A `db.key` sibling marks an estate as key-backed.
    if path
        .parent()
        .map(|parent| parent.join(persistence_kit::INSTALL_KEY_FILE).exists())
        .unwrap_or(false)
    {
        return Ok(GeometryNormalizationReport::no_op());
    }

    // Step 1: WAL checkpoint via a short-lived source connection — consolidate
    // all committed WAL pages into the main file before the schema copy.
    // Drop the connection before opening the destination to avoid two live
    // connections to the same file, which can cause SQLITE_BUSY on Windows.
    {
        let src = sqlite_open_v2(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_FULL_MUTEX,
        )??;
        src.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
    }

    // Sibling path — the temporary destination file used in steps 2–10.
    let path_str = path.to_string_lossy();
    let sibling_path = {
        let stem = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let dir = path.parent().unwrap_or(Path::new("."));
        dir.join(format!("{stem}.geo_normalize_tmp.sqlite3"))
    };
    // Best-effort: remove a stale sibling left by a prior interrupted run.
    let _ = fs::remove_file(&sibling_path);

    // Step 2: (unix) Pre-create the sibling at owner-read/write before SQLite
    // opens it. A zero-length file is treated as a fresh empty database by
    // SQLite — SQLITE_OPEN_CREATE on an existing zero-length file is safe, it
    // opens the existing file without changing permissions or truncating it.
    // This ensures the sibling is never briefly world-readable even transiently;
    // the corresponding pattern in sqlite.rs sets permissions after open, but
    // the pre-create approach is stronger because the permissive window is zero.
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        fs::OpenOptions::new()
            .write(true)
            .create(true)
            .mode(0o600)
            .open(&sibling_path)?;
    }
    #[cfg(test)]
    fire_test_hook(TestHookStage::SiblingCreated, &sibling_path);
    // Step 3: Open the DESTINATION first (fresh file, reserve=0 as main).
    // The SQLCipher attachFunc heuristic checks db->aDb[0].reserve — by making
    // the destination (reserve=0) the main connection, the condition `> 0` is
    // false and the heuristic does not fire when we ATTACH the source.
    #[cfg(not(test))]
    let dest = sqlite_open_v2(
        &sibling_path,
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE
            | OpenFlags::SQLITE_OPEN_FULL_MUTEX,
    );
    #[cfg(test)]
    let dest = {
        let open_destination = || sqlite_open_v2(
            &sibling_path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_FULL_MUTEX,
        );
        match DESTINATION_OPEN_SEAM.with(|cell| cell.borrow().clone()) {
            Some(seam) => persistence_kit::test_support::with_sqlite_initialize_override(
                seam,
                open_destination,
            ),
            None => open_destination(),
        }
    };
    let dest = match dest {
        Ok(Ok(c)) => c,
        Ok(Err(e)) => {
            let _ = fs::remove_file(&sibling_path);
            return Err(GeometryNormalizationError::Sqlite(e));
        }
        Err(e) => {
            let _ = fs::remove_file(&sibling_path);
            return Err(GeometryNormalizationError::SqliteInitialize(e));
        }
    };
    // WAL mode on the destination (matches the source's journal mode).
    if let Err(e) = dest.execute_batch("PRAGMA journal_mode = WAL;") {
        drop(dest);
        let _ = fs::remove_file(&sibling_path);
        return Err(GeometryNormalizationError::Sqlite(e));
    }

    // Step 4: ATTACH the source — dest (reserve=0) is main, so the SQLCipher
    // attachFunc heuristic condition `reserve > 0` is false → attach succeeds.
    let source_sql = sql_path(&path.to_string_lossy());
    if let Err(e) = dest.execute_batch(&format!("ATTACH {source_sql} AS source;")) {
        drop(dest);
        let _ = fs::remove_file(&sibling_path);
        return Err(GeometryNormalizationError::Sqlite(e));
    }

    // Step 5: Copy schema and data from source to dest.
    if let Err(e) = copy_schema_and_data(&dest) {
        let _ = dest.execute_batch("DETACH source;");
        drop(dest);
        let _ = fs::remove_file(&sibling_path);
        return Err(e);
    }

    // Step 6: DETACH source.
    if let Err(e) = dest.execute_batch("DETACH source;") {
        drop(dest);
        let _ = fs::remove_file(&sibling_path);
        return Err(GeometryNormalizationError::Sqlite(e));
    }

    // Step 7: Verify sibling reserve=0 (sibling has been checkpointed in
    // copy_schema_and_data, so the header is in the main file).
    let sibling_reserve = read_reserve_bytes(&sibling_path);
    if sibling_reserve != 0 {
        drop(dest);
        let _ = fs::remove_file(&sibling_path);
        return Err(GeometryNormalizationError::SiblingReserveNonZero(sibling_reserve));
    }

    // Step 8: Close the destination connection before rename. On Windows, a
    // live SQLite connection holds an exclusive lock; rename succeeds only
    // after the connection is closed.
    drop(dest);
    #[cfg(test)]
    fire_test_hook(TestHookStage::BeforeRename, &sibling_path);

    // Step 9: Atomic rename — replaces the original (reserve=12) with the
    // sibling (reserve=0). POSIX rename() is atomic on the same filesystem.
    if let Err(e) = fs::rename(&sibling_path, path) {
        let _ = fs::remove_file(&sibling_path);
        return Err(GeometryNormalizationError::Io(e));
    }
    // Restrict the canonical file and any pre-existing sidecars to
    // owner-read/write. Sidecars written after the engine reopens the estate
    // inherit the process umask; this call tightens any that were already
    // present at the canonical path before they are removed in step 10.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perm = std::fs::Permissions::from_mode(0o600);
        std::fs::set_permissions(path, perm.clone()).ok();
        for suffix in ["-wal", "-shm"] {
            std::fs::set_permissions(format!("{path_str}{suffix}"), perm.clone()).ok();
        }
    }

    // Step 10: Remove stale WAL and SHM sidecars from the original path.
    for suffix in ["-wal", "-shm"] {
        let _ = fs::remove_file(format!("{path_str}{suffix}"));
    }

    Ok(GeometryNormalizationReport {
        normalized: true,
        reserve_bytes_before: reserve,
        duration_seconds: started.elapsed().as_secs_f64(),
    })
}
