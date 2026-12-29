// Open an estate file through PersistenceKit with the estates directory's key.

use std::path::Path;

use persistence_kit::{
    install_key_path, BackendConfiguration, EstateConfiguration, EstateEncryptionConfig,
    SqliteStorage,
};

use super::files::{estate_file, read_bytes};

/// The SQLite backend for one estate file.
fn sqlite_backend(estates: &Path, uuid: &str) -> BackendConfiguration {
    BackendConfiguration::Sqlite {
        path: estate_file(estates, uuid).to_string_lossy().into_owned(),
        busy_timeout_secs: 5.0,
    }
}

fn parse_uuid(uuid: &str) -> uuid::Uuid {
    uuid::Uuid::parse_str(uuid).expect("the estate id is a uuid")
}

/// Open an estate file through PersistenceKit with the estates directory's key, as an estate
/// opener does. A file that is not encrypted under that key fails the open.
pub(crate) fn open_with_directory_key(estates: &Path, uuid: &str) -> SqliteStorage {
    let key = read_bytes(&install_key_path(estates));
    let mut config = EstateConfiguration::new(parse_uuid(uuid), sqlite_backend(estates, uuid));
    config.encryption_config = EstateEncryptionConfig::full_database_with_key(key);
    SqliteStorage::new(config).unwrap_or_else(|e| panic!("open {uuid} with the directory key: {e:?}"))
}
