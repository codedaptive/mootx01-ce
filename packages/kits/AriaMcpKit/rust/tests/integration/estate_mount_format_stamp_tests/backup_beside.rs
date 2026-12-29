use std::path::Path;

use persistence_kit::InstallKeyBackup;

pub(super) fn backup_beside(estate_dir: &Path) -> InstallKeyBackup {
    let scratch_root = estate_dir
        .parent()
        .and_then(Path::parent)
        .expect("a record from record_in sits at <scratch>/estates/<name>");
    InstallKeyBackup::Directory(scratch_root.join("backup"))
}
