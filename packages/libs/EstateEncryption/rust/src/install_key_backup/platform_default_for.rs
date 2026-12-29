#[cfg(windows)]
use crate::check_backup_folder_name;
#[cfg(not(windows))]
use crate::platform_default_from_home_in_folder;
use crate::{
    install_key_backup_registry_subkey_for, InstallKeyBackup, InstallKeyBackupProduct,
    MigrationResult,
};

impl InstallKeyBackup {
    pub fn platform_default_for(
        product: InstallKeyBackupProduct<'_>,
    ) -> MigrationResult<InstallKeyBackup> {
        #[cfg(windows)]
        {
            let subkey = install_key_backup_registry_subkey_for(product.registry_segment)?;
            check_backup_folder_name(product.folder_name)?;
            Ok(InstallKeyBackup::Registry { subkey })
        }
        #[cfg(not(windows))]
        {
            install_key_backup_registry_subkey_for(product.registry_segment)?;
            platform_default_from_home_in_folder(std::env::var_os("HOME"), product.folder_name)
        }
    }
}
