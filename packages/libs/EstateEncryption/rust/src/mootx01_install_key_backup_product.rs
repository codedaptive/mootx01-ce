use crate::{InstallKeyBackupProduct, INSTALL_KEY_BACKUP_DIRECTORY_NAME};

pub(crate) const MOOTX01_INSTALL_KEY_BACKUP_PRODUCT: InstallKeyBackupProduct<'static> =
    InstallKeyBackupProduct {
        folder_name: INSTALL_KEY_BACKUP_DIRECTORY_NAME,
        registry_segment: "MOOTx01",
    };
