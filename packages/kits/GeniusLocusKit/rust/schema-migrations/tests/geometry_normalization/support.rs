// Shared setup for the geometry normalization tests: the header reserve reader, the
// injected-reserve fixture and per-test scratch paths.

use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::encryption::sqlite_open_v2;
use rusqlite::OpenFlags;
use rusqlite::ffi as sqlite_ffi;
use std::ffi::c_void;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

// MARK: - File-header reserve reader (no SQLite connection)

/// Read byte 20 from the SQLite 3 file header: "Reserved space per page."
/// Returns None when the file is absent or shorter than 100 bytes.
pub(super) fn read_reserve_bytes(path: &PathBuf) -> Option<u8> {
    let data = fs::read(path).ok()?;
    if data.len() < 100 {
        return None;
    }
    // SQLite file format 3 specification §1.3.8: offset 20 = reserved bytes per page.
    // Apple's SEE sqlite3 sets this to 12 (per-page IV). Our estate files set this to 0.
    Some(data[20])
}

const FIXTURE_NOW: i64 = 1_755_000_000_000;

// The online-open test compiles this module but supplies its own owner.
#[allow(dead_code)]
pub(super) fn geo_test_owner() -> OwnerCredentials {
    OwnerCredentials::new("geo-normalization-test")
}

/// Create an owned estate with 12 reserved bytes per page and a known fixture row count.
pub(super) fn make_raw_reserve_estate(
    path: &PathBuf,
    row_count: usize,
    owner: &OwnerCredentials,
) -> rusqlite::Result<()> {
    let conn = sqlite_open_v2(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
    )
    .expect("SQLite initialisation refused")?;
    let mut reserve_bytes: i32 = 12;
    let rc = unsafe {
        sqlite_ffi::sqlite3_file_control(
            conn.handle(),
            std::ptr::null(),
            38,
            &mut reserve_bytes as *mut i32 as *mut c_void,
        )
    };
    if rc != sqlite_ffi::SQLITE_OK {
        return Err(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rc),
            Some(format!("SQLITE_FCNTL_RESERVE_BYTES rc={rc}")),
        ));
    }
    conn.execute_batch("PRAGMA journal_mode = WAL;")?;
    drop(conn);

    let path_str = path.to_str().expect("UTF-8 fixture path");
    let store = locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(
        path_str, FIXTURE_NOW, None, 5.0,
    )
    .expect("open the reserve=12 store");
    let estate = locus_kit::estate::Estate::create(
        Arc::new(store) as Arc<dyn locus_kit::drawer_store::DrawerStore>,
        owner.clone(),
        None,
    )
    .expect("the estate is created on the reserve=12 file");
    drop(estate);

    let conn = sqlite_open_v2(path, OpenFlags::SQLITE_OPEN_READ_WRITE)
        .expect("SQLite initialisation refused")?;
    conn.execute_batch("CREATE TABLE fixture_rows (id INTEGER PRIMARY KEY, value TEXT NOT NULL);")?;
    for i in 0..row_count {
        conn.execute(
            "INSERT INTO fixture_rows (value) VALUES (?1)",
            [format!("row{}", i)],
        )?;
    }
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
    Ok(())
}

/// A database path in its own scratch directory. The directory, with the file's
/// sidecars and any `db.key` placed beside it, is removed on pass and on panic.
/// Each caller gets its own directory, so no two tests share a `db.key`.
pub(super) fn scratch_path(label: &str) -> (scratch::ScratchDir, PathBuf) {
    let dir = scratch::ScratchDir::new(&format!("geo-{label}"));
    let path = dir.join("estate.sqlite3");
    (dir, path)
}
