//! Refuses a new estate while its `.pre-encryption` aside is the only copy.

use crate::{MigrationError, MigrationResult, pre_encryption_aside};
use std::path::Path;

/// Refuse to create a new estate at `path` while its `.pre-encryption` aside is
/// present and the canonical file is not (R-93). The aside is then the only copy
/// of the estate, and a fresh estate at `path` would bury it.
///
/// A caller about to create an estate at `path` calls this first, before it reads
/// the file's state (see `detect_estate_file_state`). The check is read-only: it
/// creates, opens, renames and removes nothing. The steps, in order:
///   0. Build the aside with `pre_encryption_aside`. `None` means `path` names no
///      file (an empty path, a path ending in `..`, the root). The result is `Ok`
///      and no probe is made.
///   1. `stat` `path` as given, following links. The canonical name counts as absent
///      in two cases only: a not-found error, and a regular file of length zero,
///      reached directly or through a link, which holds no estate bytes. A dangling
///      link is a not-found error, because its target is absent. Those two go on to
///      step 2. Any other result means the estate is not missing, so the result is
///      `Ok`: a non-empty file reached directly or through a link, a directory, a
///      FIFO. So does any other failure (ENOTDIR, ELOOP, EACCES, ENAMETOOLONG and the
///      like), because the canonical name is not proven absent.
///   2. `lstat` the aside, by its exact bytes. A not-found error gives `Ok`. An
///      entry of any kind there, a dangling link included, refuses, and so does any
///      other failure, because an entry may be there.
///   3. A refusal is `MigrationError::PreEncryptionOrphan` whose `recovery` is the
///      aside's path text (`Path::display`, unescaped).
///
/// Step 1 follows a link at the canonical name because the open would follow it, so
/// the guard judges the file the open would reach. A dangling link opens as a create:
/// the open makes the file the link names, so the name counts as absent.
///
/// No other name is consulted: not the `-wal` or `-shm` siblings of the aside, nor
/// those of `path`. They never change the result (R-92 filter discipline). The
/// message is fixed text apart from the recovery path, and it carries no key
/// material.
pub fn check_pre_encryption_orphan(path: &Path) -> MigrationResult<()> {
    // A path that names no file has no aside, so there is nothing to protect and
    // no probe is made.
    let Some(aside) = pre_encryption_aside(path) else {
        return Ok(());
    };
    // Only a name that is not there, or a zero-length regular file, goes on to the
    // aside. `metadata` follows a link at the canonical name, as the open does, so the
    // probe judges the file the open would reach. A dangling link is NotFound and
    // counts as absent; a link to a zero-length regular file is that empty file.
    match std::fs::metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Ok(meta) if meta.file_type().is_file() && meta.len() == 0 => {}
        _ => return Ok(()),
    }
    match std::fs::symlink_metadata(&aside) {
        // The aside is probed without following a link: a link there is an entry of its
        // own, dangling or not. Only a name that is not there passes. An error that does
        // not prove absence refuses too, because an entry may be there.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        _ => Err(MigrationError::PreEncryptionOrphan {
            recovery: aside.display().to_string(),
        }),
    }
}
