use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::{EstateEncryptionConfig, InstallKeyBackup, ResidencyHint};
use uuid::Uuid;

use super::SQLITE_BUSY_TIMEOUT_SECS;

pub(super) fn sqlite_estate_configuration(
    path: &str,
    install_key_backup: Option<InstallKeyBackup>,
    residency_hint: ResidencyHint,
    encryption_config: EstateEncryptionConfig,
) -> EstateConfiguration {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: SQLITE_BUSY_TIMEOUT_SECS },
    );
    config.residency_hint = residency_hint;
    config.encryption_config = encryption_config;
    match install_key_backup {
        Some(backup) => config.with_install_key_backup(backup),
        None => config,
    }
}
