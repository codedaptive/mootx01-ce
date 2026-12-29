//! Classifies the estate file at a path.

#[cfg(unix)]
use crate::open_flags;
use crate::{EstateFileState, PLAINTEXT_SQLITE_MAGIC, is_empty_regular_file, siblings_hold_nothing};
use std::path::Path;

/// Classify the estate file at `path`. Reads at most 16 bytes, and only from a
/// regular file that the path names: never from a FIFO, socket, device or
/// directory.
///
/// The steps, in order:
///   1. `lstat` the path, links not followed. A not-found error is `Absent`;
///      any other failure is `Ciphertext`, because the entry may exist (C-2).
///   2. A real directory is `Absent`.
///   3. Anything that is neither a regular file nor a link (a FIFO, socket or
///      device) is `Ciphertext`, and is never opened.
///   4. Open the path, following links, with `O_NONBLOCK | O_NOCTTY` on unix
///      (`ESTATE_HEADER_OPEN_FLAGS`, R-67). A failed open (a dangling link, for
///      one) is `Ciphertext`.
///   5. `fstat` the open file. Anything but a regular file (a link to a
///      directory, a FIFO, `/dev/null`) is `Ciphertext`, and is never read.
///   6. Read up to 16 bytes, looping over short reads until the header is full
///      or the file ends. A read error is `Ciphertext`.
///   7. Zero bytes: `Empty` if `is_empty_regular_file` holds for the `lstat`
///      and `fstat` records and `siblings_hold_nothing`, else `Ciphertext`.
///   8. 1 to 15 bytes are `Ciphertext`. Sixteen bytes are `Plaintext` if they
///      equal `PLAINTEXT_SQLITE_MAGIC`, else `Ciphertext`.
///
/// A file that cannot be read, and a file of 1 to 15 bytes, classify as
/// `Ciphertext`, never `Absent` or `Empty`, so a caller never creates a fresh
/// estate over a file it does not understand: a short file holds bytes, and
/// they may be the start of an estate (C-2). A link to an empty file, or to
/// `/dev/null`, is `Ciphertext`, so no estate is created through a link (R-46).
/// A link to a FIFO is opened `O_NONBLOCK`, so the open cannot block, and then
/// refused at step 5, so its bytes are never read as a header. A link to a
/// terminal is opened `O_NOCTTY` (R-67), so the open cannot make that terminal
/// this process's controlling terminal; step 5 refuses it as well.
///
/// This function reads bytes directly and never opens a SQLite connection: a
/// connection cannot classify a file whose key the caller does not have, and
/// guess-then-catch turns an unrelated failure into a misclassification.
///
/// It does not consult the `.pre-encryption` aside. An absent path is `Absent`
/// whether or not that aside exists, so a caller about to create an estate on
/// `Absent` calls `check_pre_encryption_orphan` first (R-93).
pub fn detect_estate_file_state(path: &Path) -> EstateFileState {
    let meta = match std::fs::symlink_metadata(path) {
        Ok(m) => m,
        // Only a name that is not there is `Absent`. Any other `lstat` failure
        // (EACCES behind an unsearchable directory, ENOTDIR under a regular
        // file) can hide an estate this process cannot see, so it is
        // `Ciphertext`, and no fresh estate is created over it (C-2).
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return EstateFileState::Absent,
        Err(_) => return EstateFileState::Ciphertext,
    };
    // A directory at the estate path is not a plaintext database, and must
    // not be reported as one.
    if meta.is_dir() {
        return EstateFileState::Absent;
    }
    let kind = meta.file_type();
    if !kind.is_file() && !kind.is_symlink() {
        return EstateFileState::Ciphertext;
    }
    // A link is followed for the open, as it is for every state but `Empty`,
    // so `O_NOFOLLOW` is not set. `O_NONBLOCK` on unix keeps a link to a FIFO
    // from blocking the open; step 5 refuses the FIFO before any read.
    // `O_NOCTTY` keeps a link to a terminal from making it this process's
    // controlling terminal (R-67); step 5 refuses the terminal before any read.
    // `O_CLOEXEC` is set by std on every open, so it is not listed here.
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.custom_flags(open_flags::ESTATE_HEADER_OPEN_FLAGS);
    }
    let mut file = match options.open(path) {
        Ok(f) => f,
        Err(_) => return EstateFileState::Ciphertext,
    };
    // `fstat` comes before any read. A FIFO, socket or device can block a read
    // or hand over its buffer, and none of them is an estate.
    let opened = match file.metadata() {
        Ok(m) if m.is_file() => m,
        _ => return EstateFileState::Ciphertext,
    };
    // A single `read` may return fewer bytes than asked on a regular file, so
    // loop until the header is full or the file ends. `Interrupted` is retried.
    use std::io::Read as _;
    let mut head = [0u8; 16];
    let mut filled = 0usize;
    while filled < head.len() {
        match file.read(&mut head[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return EstateFileState::Ciphertext,
        }
    }
    if filled == head.len() {
        return if head == PLAINTEXT_SQLITE_MAGIC {
            EstateFileState::Plaintext
        } else {
            EstateFileState::Ciphertext
        };
    }
    if filled == 0 && is_empty_regular_file(&meta, &opened) && siblings_hold_nothing(path) {
        EstateFileState::Empty
    } else {
        // 1 to 15 bytes, or a sibling with content: not a readable plaintext
        // estate, and not provably empty.
        EstateFileState::Ciphertext
    }
}
