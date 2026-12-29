//! commands/backup_paths.rs — the install key backup folder's paths the
//! upgrade's owner-only pass restricts (S-564).

use std::io;
use std::path::{Path, PathBuf};

use persistence_kit::InstallKeyBackup;

use super::upgrade_owner_only_private_files::OwnerOnlyFileFailure;

/// The most entries the pass reads from the backup folder. The folder holds
/// one record per estate directory (`install_key_backup_record_name`) plus at
/// most a few publish temps (`BACKUP_TEMP_ATTEMPTS`, 8). A catalog holds tens
/// of estates, so 1024 is wide room, and it still caps the memory and the sort
/// time a folder someone filled can cost.
#[cfg_attr(all(not(windows), not(test)), expect(dead_code, reason = "only the Windows pass reads the backup folder"))]
pub(crate) const MAX_BACKUP_FOLDER_ENTRIES: usize = 1024;

/// One entry directly inside a folder, with whether it is a regular file.
type FolderEntries = Box<dyn Iterator<Item = io::Result<(PathBuf, bool)>>>;

/// The backup folder's paths the pass restricts: the folder itself first, then
/// each regular file `list` names in it, sorted by path. `list` gives each
/// entry directly inside the folder with whether it is a regular file; the
/// Windows pass answers without following links, so links and subfolders are
/// left out. A missing folder (`NotFound`) gives no paths; any other listing
/// error, or an error on one entry, is a failure naming the folder. At most
/// `MAX_BACKUP_FOLDER_ENTRIES + 1` entries are read: a folder with more than
/// `MAX_BACKUP_FOLDER_ENTRIES` is a failure naming the folder. The registry
/// backup holds no file.
#[cfg_attr(all(not(windows), not(test)), expect(dead_code, reason = "only the Windows pass reads the backup folder"))]
pub(crate) fn backup_paths(
    backup: &InstallKeyBackup,
    list: &mut dyn FnMut(&Path) -> io::Result<FolderEntries>,
) -> Result<Vec<PathBuf>, OwnerOnlyFileFailure> {
    let folder = match backup {
        InstallKeyBackup::Directory(folder) => folder,
        #[cfg(windows)]
        InstallKeyBackup::Registry { .. } => return Ok(Vec::new()),
    };
    let fail = |source| OwnerOnlyFileFailure { path: folder.clone(), source };
    let entries = match list(folder) {
        Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => return Err(fail(source)),
        Ok(entries) => entries,
    };
    let mut files = Vec::new();
    for (index, entry) in entries.take(MAX_BACKUP_FOLDER_ENTRIES + 1).enumerate() {
        if index == MAX_BACKUP_FOLDER_ENTRIES {
            return Err(fail(io::Error::other(format!(
                "install key backup folder holds more than {MAX_BACKUP_FOLDER_ENTRIES} entries"
            ))));
        }
        match entry.map_err(fail)? {
            (path, true) => files.push(path),
            (_, false) => {}
        }
    }
    files.sort();
    Ok(std::iter::once(folder.clone()).chain(files).collect())
}

#[cfg(test)]
#[path = "backup_paths_tests.rs"]
mod tests;
