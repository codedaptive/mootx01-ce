//! The public owner-only file create (S-564 item 3): EstateEncryption's own
//! backup-record temp uses it, and it is public so other crates can use it.

use super::{create_new_unpinned, pin_owner_only};
use std::fs::File;
use std::io;
use std::path::Path;

/// Create `path` as a new file that only the user this process runs as can
/// reach, from the moment it exists, and return it open for writing.
///
/// - **New only.** Any entry already at `path` (file, folder, link) fails the
///   call with `ErrorKind::AlreadyExists` and is left untouched; a link at
///   `path` is never followed, so nothing is created at its target.
/// - **unix:** opened `O_CREAT|O_EXCL|O_NOFOLLOW` with mode 0600, then the mode
///   is pinned to exactly 0600 (`fchmod`), since the umask can only clear bits.
/// - **Windows:** the file is created with an access list, given at creation,
///   naming only this user, with inheritance from its folder off. The folder's
///   volume is checked before the create and the file's volume after it: a
///   volume that keeps no access lists (FAT, exFAT) would drop the list, so it
///   fails the call (`ErrorKind::Unsupported`, "owner-only access list: the
///   volume keeps no access lists").
/// - **Other targets:** no owner-only form exists, so the call fails with
///   `ErrorKind::Unsupported` ("owner-only access list: no owner-only form for
///   this platform") and creates nothing.
///
/// A failure after the file was created (the mode pin, the Windows volume
/// check) removes it, best effort, and returns that failure's error unchanged.
/// The create's own error, and on Windows the folder open's (a missing folder),
/// is the OS error as is, its code intact; the other Windows calls before the
/// create fail reading "owner-only access list: <call> failed: <os>".
pub fn create_new_owner_only(path: &Path) -> io::Result<File> {
    create_new_owner_only_with(path, pin_owner_only)
}

/// The body of `create_new_owner_only`, with the pin injected so a test can
/// fail it on any host: the raw create (`create_new_unpinned`), then `pin`.
/// A failed pin drops the file, removes `path` and returns the pin's error.
///
/// Public at the crate root only under the test-only `test-seams` feature, for tests.
pub fn create_new_owner_only_with(
    path: &Path,
    pin: impl FnOnce(&File) -> io::Result<()>,
) -> io::Result<File> {
    let file = create_new_unpinned(path)?;
    if let Err(e) = pin(&file) {
        drop(file);
        // Best effort: the pin's error is the one that says why the create
        // failed, so a failed removal is not reported over it.
        let _ = std::fs::remove_file(path);
        return Err(e);
    }
    Ok(file)
}
