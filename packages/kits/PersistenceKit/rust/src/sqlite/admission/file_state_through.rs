use std::path::Path;

use rusqlite::Connection;

use super::wal_holds_nothing::{is_empty_regular, wal_holds_nothing};
use crate::main_file_head::main_file_head;
use estate_encryption::EstateFileState;

/// The state the admission decides the key for, with no descriptor of its
/// own on the file: `lstat` records, and the length and header read through
/// `conn`'s descriptor (`main_file_head`). The same classes as
/// `detect_estate_file_state`, by the same rules but one:
///
/// - Nothing at the path is `Absent`, and so is a directory. Any other `lstat`
///   failure, and anything but a regular file, is `Ciphertext`.
/// - A zero-length file is `Empty` when it has one link and its `-wal` holds
///   nothing; otherwise `Ciphertext` (the admission has already refused one
///   beside a `-wal` that is not empty, and R-55 one with other links, so
///   that answer comes only from a file that changed since). Unlike
///   `detect_estate_file_state`, the `-journal` is not consulted: SQLite does
///   not treat a journal beside a zero-length file as hot.
/// - Sixteen or more bytes are `Plaintext` when they start with the SQLite
///   magic; anything else (1 to 15 bytes, no magic, a failed read) is
///   `Ciphertext`.
///
/// The answer is unlocked, as `detect_estate_file_state`'s is; the
/// classification under the shared lock is what the admission reports.
pub(super) fn file_state_through(conn: &Connection, file: &Path) -> EstateFileState {
    let meta = match file.symlink_metadata() {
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
    let Some((size, head)) = main_file_head(conn) else {
        return EstateFileState::Ciphertext;
    };
    if size == 0 {
        return if is_empty_regular(file) && wal_holds_nothing(file) {
            EstateFileState::Empty
        } else {
            EstateFileState::Ciphertext
        };
    }
    if size >= head.len() as i64 && head == estate_encryption::PLAINTEXT_SQLITE_MAGIC {
        EstateFileState::Plaintext
    } else {
        EstateFileState::Ciphertext
    }
}
