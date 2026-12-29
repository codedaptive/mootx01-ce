// Open an estate file as an opener does (with the directory key, or as plaintext), and the
// shared ciphertext check built on it.

use std::path::Path;

use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::{install_key_path, EstateEncryptionConfig, SqliteStorage};

use super::case::Case;
use super::estate_files::{
    assert_ciphertext, assert_directory_key, estate_file, make_sqlite_storage, read_bytes,
};
use crate::estate_admin::EstateAdmin;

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
fn open_with_directory_key(estates: &Path, uuid: &str) -> SqliteStorage {
    let key = read_bytes(&install_key_path(estates));
    let mut config = EstateConfiguration::new(parse_uuid(uuid), sqlite_backend(estates, uuid));
    config.encryption_config = EstateEncryptionConfig::full_database_with_key(key);
    SqliteStorage::new(config).unwrap_or_else(|e| panic!("open {uuid} with the directory key: {e:?}"))
}

/// Open an estate file as plaintext SQLite. A file that is encrypted fails the open.
pub(crate) fn open_plaintext(estates: &Path, uuid: &str) -> SqliteStorage {
    let mut config = EstateConfiguration::new(parse_uuid(uuid), sqlite_backend(estates, uuid));
    config.encryption_config = EstateEncryptionConfig::plaintext();
    SqliteStorage::new(config).unwrap_or_else(|e| panic!("open {uuid} as plaintext: {e:?}"))
}

/// Construct SQLite storage, then check its ciphertext and the directory key after
/// releasing both storage handles.
pub(crate) fn assert_makes_ciphertext(case: &Case, admin: &EstateAdmin) {
    let estates = case.estates();
    let (uuid, store, storage) = make_sqlite_storage(admin, &estates);
    drop(store);
    drop(storage);
    assert_ciphertext(&estate_file(&estates, &uuid));
    assert_directory_key(&estates);
    drop(open_with_directory_key(&estates, &uuid));
}
