use std::path::Path;

use persistence_kit::InstallKeyBackup;

use super::{AdminError, EstateAdmin};
use crate::new_estate_posture::{obtain_directory_key, NewEstatePosture};

impl EstateAdmin {
    pub(super) fn new_estate_key(
        &self,
    ) -> Result<(NewEstatePosture, Option<Vec<u8>>), AdminError> {
        let estates_dir = Path::new(&self.estates_directory);
        match self.posture_source.resolve() {
            NewEstatePosture::Off => Ok((NewEstatePosture::Off, None)),
            NewEstatePosture::Plaintext => Ok((NewEstatePosture::Plaintext, None)),
            NewEstatePosture::Encrypted => {
                let backup = match &self.install_key_backup {
                    Some(backup) => backup.clone(),
                    None => InstallKeyBackup::platform_default()
                        .map_err(|e| AdminError::EstateKeyUnavailable { reason: e.to_string() })?,
                };
                match obtain_directory_key(estates_dir, &backup, true) {
                    Ok(Some(key)) => Ok((NewEstatePosture::Encrypted, Some(key))),
                    Ok(None) => Err(AdminError::EstateKeyUnavailable {
                        reason: "the key step returned no key".to_string(),
                    }),
                    Err(reason) => Err(AdminError::EstateKeyUnavailable { reason }),
                }
            }
        }
    }
}
