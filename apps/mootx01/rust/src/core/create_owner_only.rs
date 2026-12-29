//! `create_owner_only`: a new file only its owner can open, private from the
//! moment it exists (S-558). Linux and macOS: mode 0600 at creation, with
//! `O_NOFOLLOW` so a link at the path is refused. Windows: PersistenceKit's
//! owner-only create (`persistence_kit::create_new_owner_only`), which gives
//! the file an access list naming only this user at creation and refuses a
//! volume that keeps no access lists (FAT, exFAT) with `Unsupported`.

use std::fs::File;
use std::io;
use std::path::Path;

/// Creates `path`, which must not exist, so that only the user the process
/// runs as can open it. An existing file or link at `path` is an error
/// (`AlreadyExists`, or the refused link's error) and is left as it was.
#[cfg(unix)]
pub fn create_owner_only(path: &Path) -> io::Result<File> {
    use std::fs::OpenOptions;
    use std::os::unix::fs::OpenOptionsExt;

    OpenOptions::new()
        .write(true)
        .create_new(true)
        .custom_flags(libc::O_NOFOLLOW)
        .mode(0o600)
        .open(path)
}

/// Creates `path`, which must not exist, so that only the user the process
/// runs as can open it, through PersistenceKit's owner-only create: any entry
/// already at `path` is `AlreadyExists` and left as it was (a link is never
/// followed), and a volume that keeps no access lists is `Unsupported`.
#[cfg(windows)]
pub fn create_owner_only(path: &Path) -> io::Result<File> {
    persistence_kit::create_new_owner_only(path)
}
