use std::path::Path;

use persistence_kit::InstallKeyBackup;

use super::backup_beside::backup_beside;

pub(super) fn backup_for_path(path: &str) -> InstallKeyBackup {
    backup_beside(Path::new(path).parent().expect("an estate path names a file inside its estate directory"))
}
