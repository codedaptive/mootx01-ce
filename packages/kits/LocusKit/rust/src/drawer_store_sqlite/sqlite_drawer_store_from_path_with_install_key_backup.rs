use super::SqliteDrawerStore;
use crate::error::LocusKitError;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::InstallKeyBackup;
use substrate_types::hlc::HLCGenerator;
use uuid::Uuid;

impl SqliteDrawerStore {
    pub fn from_path_with_install_key_backup(
        path: &str,
        now: i64,
        hlc: Option<HLCGenerator>,
        busy_timeout_secs: f64,
        install_key_backup: Option<InstallKeyBackup>,
    ) -> Result<Self, LocusKitError> {
        let config = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path.to_string(),
                busy_timeout_secs,
            },
        );
        let config = match install_key_backup {
            Some(backup) => config.with_install_key_backup(backup),
            None => config,
        };
        Self::from_path_with_config(config, now, hlc)
    }
}
