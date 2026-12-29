use std::path::Path;

use genius_locus_kit::EstateManifestEncryption;
use persistence_kit::estate_migration::{detect_estate_file_state, EstateFileState};
use persistence_kit::{EstateEncryptionConfig, InstallKeyBackup};

use super::{estate_key_directory, install_key_beside};

pub(crate) fn create_open_config(
    database_path: &Path,
    encryption_config: EstateEncryptionConfig,
    install_key_backup: Option<&InstallKeyBackup>,
    frozen: bool,
) -> Result<EstateEncryptionConfig, String> {
    if frozen
        || !matches!(detect_estate_file_state(database_path), EstateFileState::Absent | EstateFileState::Empty)
    {
        return Ok(encryption_config);
    }
    match (EstateManifestEncryption::for_config(&encryption_config), install_key_beside(database_path)) {
        (EstateManifestEncryption::Encrypted, false) => {
            let refusal = |error: &dyn std::fmt::Display| {
                let path_text = database_path.to_string_lossy();
                format!("aria-mcp: cannot open SQLite estate at {path_text:?}: {error}")
            };
            persistence_kit::check_pre_encryption_orphan(database_path).map_err(|error| refusal(&error))?;
            let backup = match install_key_backup {
                Some(backup) => backup.clone(),
                None => InstallKeyBackup::platform_default().map_err(|error| refusal(&error))?,
            };
            let key = persistence_kit::ensure_install_key(estate_key_directory(database_path), &backup)
                .map_err(|error| refusal(&error))?;
            Ok(EstateEncryptionConfig::full_database_with_key(key))
        }
        (EstateManifestEncryption::Plaintext, true) => Ok(EstateEncryptionConfig::off()),
        _ => Ok(encryption_config),
    }
}
