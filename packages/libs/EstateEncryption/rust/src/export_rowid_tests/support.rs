//! What the rowid vectors share: the key, the plaintext source, the export and its
//! refusal, and the readers of the source and the copy.

use crate::*;
use std::path::{Path, PathBuf};

/// The key each copy is written and opened with: 32 bytes of 0x5c.
pub(super) const KEY: [u8; INSTALL_KEY_BYTE_COUNT] = [0x5c; INSTALL_KEY_BYTE_COUNT];

/// Builds a plaintext source at `dir/estate.sqlite` by running `setup`, closes it,
/// and checks that it classifies as plaintext, because the export refuses anything
/// else. The source is written with no key, so its main file keeps the plaintext
/// header.
pub(super) fn plaintext_source(dir: &Path, setup: &str) -> PathBuf {
    let path = dir.join("estate.sqlite");
    let conn = sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("create the source");
    conn.execute_batch(setup).expect("build the source");
    drop(conn);
    assert_eq!(
        detect_estate_file_state(&path),
        EstateFileState::Plaintext,
        "the source fixture must be a plaintext estate"
    );
    path
}

/// Exports `source` with `KEY` to `dir/copy.sqlite` and returns the copy's path. A
/// failed export fails the test, because every vector reads the copy.
pub(super) fn export(source: &Path, dir: &Path) -> PathBuf {
    let copy = dir.join("copy.sqlite");
    export_encrypted_copy(source, &copy, &KEY).expect("the export must succeed");
    copy
}

/// Opens the copy with `KEY`.
pub(super) fn open_copy(copy: &Path) -> Connection {
    open_raw(copy, Some(&KEY)).expect("open the copy with the key")
}

/// Opens the plaintext source with no key.
pub(super) fn open_source(source: &Path) -> Connection {
    open_raw(source, None).expect("open the source")
}

/// Every row of `sql`, mapped by `map`, in the query's order.
pub(super) fn select<T>(
    conn: &Connection,
    sql: &str,
    map: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
) -> Vec<T> {
    let mut stmt = conn.prepare(sql).expect("prepare the query");
    let rows = stmt.query_map([], map).expect("run the query");
    rows.collect::<rusqlite::Result<Vec<T>>>().expect("read the rows")
}

/// The statement stored in the source's `sqlite_master` for the table `name`. The
/// forgery vectors compare it with the forged text first, so a forgery that did not
/// take effect fails the fixture and cannot read as a clean export.
pub(super) fn stored_table_sql(source: &Path, name: &str) -> String {
    open_source(source)
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1;",
            [name],
            |r| r.get::<_, String>(0),
        )
        .expect("read the stored table statement")
}

/// Runs the export of `source` into `dir/copy.sqlite`, where the export must be
/// refused with a SQLite-step failure, and returns that failure's `(step, detail)`.
/// The refusal must leave no file at the destination or at its `-wal`, `-shm` and
/// `-journal` siblings: step 9 removes what step 7 created. A successful export
/// fails the test here, with the `Ok` it returned in the message.
pub(super) fn export_refusal(source: &Path, dir: &Path) -> (String, String) {
    let copy = dir.join("copy.sqlite");
    let (step, detail) = match export_encrypted_copy(source, &copy, &KEY) {
        Err(MigrationError::Sqlite { step, detail }) => (step, detail),
        other => panic!("the export must be refused with a SQLite-step failure, got {other:?}"),
    };
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let path = sibling(&copy, suffix);
        assert!(!path.exists(), "a refused export must leave no file at {}", path.display());
    }
    (step, detail)
}
