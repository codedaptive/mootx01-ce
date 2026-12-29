//! `read_challenge_file_as`: the command's checked read of the daemon's
//! owner-only challenge file.

use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use std::path::Path;

/// The bytes of the regular file at `path`, refused when it holds more than
/// `limit` bytes. Linux and macOS: opened with `O_NOFOLLOW` (a link is
/// refused) and `O_NONBLOCK` (a FIFO cannot block the open), and refused
/// unless the opened file is a regular file owned by `expected_uid`.
#[cfg(unix)]
pub fn read_challenge_file_as(path: &Path, expected_uid: u32, limit: usize) -> io::Result<Vec<u8>> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.uid() != expected_uid {
        return Err(not_own_file());
    }
    read_capped(file, limit)
}

/// Windows: opened without following a reparse point (a link is refused)
/// and refused unless the opened file is a regular file. There is no uid;
/// `expected_uid` is not read. The daemon creates the file with a
/// protected access list naming only its user (S-558), so another user
/// cannot have written it.
#[cfg(windows)]
pub fn read_challenge_file_as(path: &Path, _expected_uid: u32, limit: usize) -> io::Result<Vec<u8>> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
    let file = OpenOptions::new().read(true).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT).open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(not_own_file());
    }
    read_capped(file, limit)
}

/// The file's bytes, or an error when there are more than `limit`.
fn read_capped(file: File, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.take(u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1)).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "the challenge file is too large"));
    }
    Ok(bytes)
}

fn not_own_file() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, "the challenge file is not this user's own regular file")
}
