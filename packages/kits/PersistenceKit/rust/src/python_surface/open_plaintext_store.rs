use crate::{
    install_key_path_occupied, BackendConfiguration, EstateConfiguration, EstateEncryptionConfig, SqliteStorage,
    StorageError, StorageResult,
};
use estate_encryption::{detect_estate_file_state, EstateFileState};
use std::path::Path;

pub(crate) fn open_plaintext_store(path: &str) -> StorageResult<SqliteStorage> {
    let file = Path::new(path);
    let directory = file.parent().filter(|parent| !parent.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let refusal = match detect_estate_file_state(file) {
        EstateFileState::Ciphertext => {
            Some(format!("persistencekit opens plaintext stores only: {path} is not a plaintext SQLite database"))
        }
        EstateFileState::Absent | EstateFileState::Empty if install_key_path_occupied(directory) => {
            Some(format!("persistencekit never reads the install key: an install key sits beside {path}"))
        }
        EstateFileState::Absent | EstateFileState::Empty | EstateFileState::Plaintext => None,
    };
    if let Some(reason) = refusal {
        return Err(StorageError::InvalidConfiguration { reason });
    }
    SqliteStorage::new(EstateConfiguration {
        encryption_config: EstateEncryptionConfig::plaintext(),
        ..EstateConfiguration::new(
            uuid::Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: path.to_owned(), busy_timeout_secs: 5.0 },
        )
    })
}
