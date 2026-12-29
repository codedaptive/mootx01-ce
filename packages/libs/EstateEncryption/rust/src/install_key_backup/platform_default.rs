use crate::{InstallKeyBackup, MigrationResult, MOOTX01_INSTALL_KEY_BACKUP_PRODUCT};

impl InstallKeyBackup {
    pub fn platform_default() -> MigrationResult<InstallKeyBackup> {
        Self::platform_default_for(MOOTX01_INSTALL_KEY_BACKUP_PRODUCT)
    }
}
