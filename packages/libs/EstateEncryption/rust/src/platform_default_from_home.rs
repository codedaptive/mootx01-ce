use crate::{
    platform_default_from_home_in_folder, InstallKeyBackup, MigrationResult,
    INSTALL_KEY_BACKUP_DIRECTORY_NAME,
};

#[cfg(not(windows))]
pub fn platform_default_from_home(
    home: Option<std::ffi::OsString>,
) -> MigrationResult<InstallKeyBackup> {
    platform_default_from_home_in_folder(home, INSTALL_KEY_BACKUP_DIRECTORY_NAME)
}
