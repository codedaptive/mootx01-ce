use crate::manager::ManagerError;
use crate::new_estate_posture::{obtain_directory_key, NewEstatePosture};

use crate::resident_host::ResidentHost;

impl ResidentHost {
    pub(super) fn settle_directory_key(&self) -> Result<(), ManagerError> {
        let posture = self.config.posture_source.resolve();
        if posture == NewEstatePosture::Off {
            return Ok(());
        }
        let backup = match &self.config.install_key_backup {
            Some(backup) => backup.clone(),
            None => persistence_kit::InstallKeyBackup::platform_default()
                .map_err(|e| ManagerError::Storage { reason: e.to_string() })?,
        };
        let estates_dir = std::path::Path::new(&self.config.estates_directory);
        obtain_directory_key(estates_dir, &backup, posture == NewEstatePosture::Encrypted)
            .map_err(|reason| ManagerError::Storage { reason })?;
        Ok(())
    }
}
