//! served_repeat.rs — whether a mount repeats an estate this serve already
//! serves, checked before the mount opens.

use std::path::{Path, PathBuf};

use super::{served_directory_key, EstateFileKey, MountSkipReason};

/// The skip for a mount whose SQLite `directory` is a served directory, or
/// whose estate file `database` is a served estate file: the skip line's
/// message, the served estate's UUID (`MountSkipReport::estate_uuid`) and the
/// reason. `None` when the mount repeats neither, or is not a SQLite estate.
///
/// The directory is checked first, so a symlinked directory is reported as a
/// directory repeat. A `database` that does not exist yet has no key
/// (`EstateFileKey::of`), so it repeats no served file and its own open decides.
pub(super) fn served_repeat(
    directory: Option<&Path>,
    database: Option<&Path>,
    served_directories: &[(PathBuf, uuid::Uuid)],
    served_files: &[(EstateFileKey, uuid::Uuid)],
) -> Option<(String, uuid::Uuid, MountSkipReason)> {
    if let Some(directory) = directory {
        let directory_key = served_directory_key(directory);
        if let Some((_, served_id)) = served_directories.iter().find(|(served, _)| *served == directory_key) {
            let message =
                format!("the estate directory {} is already served; an estate is served once", directory.display());
            return Some((message, *served_id, MountSkipReason::ServedDirectory));
        }
    }
    let database = database?;
    let key = EstateFileKey::of(database)?;
    let served_id = served_files.iter().find(|(served, _)| served.names_same_file(&key)).map(|(_, id)| *id)?;
    // The mount's own path (the link), as its record names it.
    let message = format!("the estate file {} is already served; an estate is served once", database.display());
    Some((message, served_id, MountSkipReason::ServedFile))
}
