//! The record of what an export destination's create found absent, and the identity check after the create.

use crate::MigrationResult;
#[cfg(unix)]
use crate::{resolved_path, sibling, sqlite_error};
use std::path::Path;

/// Which members of the destination family were absent at the moment the
/// destination was created: `-wal`, `-shm` and `-journal`. A failed export
/// removes only the siblings recorded as absent here, so a sibling that predates
/// the call is never touched.
#[derive(Clone, Copy)]
pub(crate) struct CreatedDestination {
    pub(crate) wal_was_absent: bool,
    pub(crate) shm_was_absent: bool,
    pub(crate) journal_was_absent: bool,
}

/// True when the just-created `created` file is the source database or one of
/// its `-wal`, `-shm` or `-journal` files, judged by device and inode with links
/// followed. Step 4 compares spellings, and a spelling is not identity on a
/// case-insensitive volume: `estate.sqlite-WAL` is a different string from
/// `estate.sqlite-wal`, and an absent file has no inode to compare, yet creating
/// the first makes the file SQLite opens as the source's WAL. Once the file
/// exists the question has an answer that does not depend on spelling, so it is
/// asked here, right after the exclusive create. The source's siblings are named
/// from the spelled path and from its resolved path, because SQLite places them
/// beside the resolved file.
///
/// On non-unix targets there is no device and inode to compare, so this is
/// `false` there, as the hard-link comparison in `is_source_file` is.
#[cfg(unix)]
pub(crate) fn created_file_is_source_family(source: &Path, created: &std::fs::File) -> MigrationResult<bool> {
    use std::os::unix::fs::MetadataExt;
    let created = created
        .metadata()
        .map_err(|_| sqlite_error("attach", "the destination could not be checked"))?;
    let resolved = resolved_path(source);
    for base in std::iter::once(source).chain(resolved.as_deref()) {
        for suffix in ["", "-wal", "-shm", "-journal"] {
            if let Ok(other) = std::fs::metadata(sibling(base, suffix)) {
                if other.dev() == created.dev() && other.ino() == created.ino() {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

#[cfg(not(unix))]
pub(crate) fn created_file_is_source_family(_source: &Path, _created: &std::fs::File) -> MigrationResult<bool> {
    Ok(false)
}
