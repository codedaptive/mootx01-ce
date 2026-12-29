//! Classify an estate file for the key decision with no descriptor of our own
//! on it: its `lstat` record, and the length and 16-byte head read through
//! a SQLite connection's own VFS file (`main_file_head`). Opening and closing a
//! second descriptor would release every POSIX lock this process holds on the
//! file (S-257).
//!
//! Dropping a connection that ran no SQL releases nothing another connection
//! holds: SQLite's `unixClose` defers closing the descriptor while any
//! connection in this process holds a lock on the inode (`setPendingFd`), and
//! the pager opens the `-wal` only on its first read (`sqlite3PagerSharedLock`),
//! so such a close neither checkpoints nor deletes a `-wal`.

use std::path::Path;

use estate_encryption::{EstateFileState, PLAINTEXT_SQLITE_MAGIC};
use rusqlite::Connection;

use crate::main_file_head::main_file_head;
use crate::StorageResult;

/// The class `detect_estate_file_state` gives the file at `path`, without its
/// descriptor. `connection` is called only when the path is a regular file; it
/// returns a connection open on that file, `Ok(None)` when the open failed, or
/// `Err` when `sqlite_open_v2` refused before opening because SQLite's
/// initialisation failed.
///
/// - `lstat` NotFound is `Absent`; any other `lstat` failure is `Ciphertext`. A
///   directory is `Absent`; anything but a regular file, a symbolic link
///   included, is `Ciphertext`, never followed or opened. Every caller refuses a
///   link before calling this (SPEC I-29).
/// - A refused initialisation is classified by `detect_estate_file_state`
///   itself: the refusal is recorded once for the whole process, so no
///   connection in this process exists to hold a lock its descriptor could drop.
/// - With no connection, the path is `lstat`ed again: NotFound is `Absent`,
///   anything else `Ciphertext`. With no head (the VFS call failed), `Ciphertext`.
/// - Sixteen or more bytes are `Plaintext` when they start with the SQLite
///   magic, else `Ciphertext`; 1 to 15 bytes are `Ciphertext`.
/// - Zero bytes are `Empty` when the `lstat` record is a regular file of length
///   zero with one link (unix) and the `-wal` and `-journal` siblings hold
///   nothing (`siblings_hold_nothing`); otherwise `Ciphertext`.
pub(crate) fn estate_file_state_through<C: std::borrow::Borrow<Connection>>(
    path: &Path,
    connection: impl FnOnce() -> StorageResult<Option<C>>,
) -> EstateFileState {
    let meta = match path.symlink_metadata() {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return EstateFileState::Absent,
        Err(_) => return EstateFileState::Ciphertext,
    };
    if meta.is_dir() {
        return EstateFileState::Absent;
    }
    if !meta.file_type().is_file() {
        return EstateFileState::Ciphertext;
    }
    let conn = match connection() {
        Ok(Some(conn)) => conn,
        Ok(None) => {
            return match path.symlink_metadata() {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => EstateFileState::Absent,
                _ => EstateFileState::Ciphertext,
            }
        }
        Err(_) => return estate_encryption::detect_estate_file_state(path),
    };
    match main_file_head(conn.borrow()) {
        Some((size, head)) if size >= head.len() as i64 && head == PLAINTEXT_SQLITE_MAGIC => EstateFileState::Plaintext,
        Some((0, _)) if is_empty_regular(&meta) && siblings_hold_nothing(path) => EstateFileState::Empty,
        _ => EstateFileState::Ciphertext,
    }
}

/// Whether an `lstat` record is a regular file of length zero with one hard link
/// (the link count on unix only).
fn is_empty_regular(meta: &std::fs::Metadata) -> bool {
    #[cfg(unix)]
    let one_link = {
        use std::os::unix::fs::MetadataExt as _;
        meta.nlink() == 1
    };
    #[cfg(not(unix))]
    let one_link = true;
    meta.file_type().is_file() && meta.len() == 0 && one_link
}

/// Whether `<path>-wal` and `<path>-journal` are each absent, or by `lstat` a
/// regular file of length zero with one link: SQLite may replay what either
/// holds, so a zero-length file beside one with data is no new database.
fn siblings_hold_nothing(path: &Path) -> bool {
    ["-wal", "-journal"].iter().all(|suffix| {
        let mut sibling = path.as_os_str().to_os_string();
        sibling.push(suffix);
        match Path::new(&sibling).symlink_metadata() {
            Ok(meta) => is_empty_regular(&meta),
            Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        }
    })
}
