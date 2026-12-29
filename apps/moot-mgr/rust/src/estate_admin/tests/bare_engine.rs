// codechi:test rit
// A bare `EstateAdmin` (encrypted source) makes its first SQLite storage ciphertext under a
// new estates-directory key.

use std::path::Path;

use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::{install_key_path, EstateEncryptionConfig, SqliteStorage};

use super::support::{remove_key_backup, TEST_NOW_SECS};
use crate::admin_payloads::EstateBackendKind;
use crate::estate_admin::EstateAdmin;

/// The first 16 bytes of every plaintext SQLite file. An encrypted file starts with other bytes.
const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// The ids of the estate files directly in `estates`: the `.sqlite` files whose stem is a
/// uuid, sorted. A missing directory holds none.
fn estate_file_ids(estates: &Path) -> Vec<String> {
    let mut ids: Vec<String> = match std::fs::read_dir(estates) {
        Ok(entries) => entries
            .filter_map(|e| {
                let name = e.expect("read the estates directory").file_name().into_string().ok()?;
                let stem = name.strip_suffix(".sqlite")?;
                uuid::Uuid::parse_str(stem).ok().map(|_| stem.to_string())
            })
            .collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => panic!("read the estates directory {}: {e}", estates.display()),
    };
    ids.sort();
    ids
}

fn first_16_bytes(path: &Path) -> Vec<u8> {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    assert!(bytes.len() >= 16, "{} holds data", path.display());
    bytes[..16].to_vec()
}

/// `EstateAdmin::new` with no posture named. Its source is encrypted, so the first SQLite
/// storage in a fresh estates directory is ciphertext under a new `<estates>/db.key`,
/// and the file opens with that key, without opening an estate in the coordinator.
#[test]
fn bare_admin_engine_provisions_ciphertext_under_a_new_directory_key() {
    let root = std::env::temp_dir().join(format!(
        "moot-mgr-shipping-bare-encrypted-{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4(),
    ));
    std::fs::create_dir_all(&root).expect("create the scratch root");
    let estates = root.join("estates");
    let admin = EstateAdmin::new(estates.to_string_lossy().into_owned(), root.join("identity"));
    let before = estate_file_ids(&estates);
    let (_new_database, store, storage) = admin
        .make_storage(EstateBackendKind::Sqlite, uuid::Uuid::new_v4(), TEST_NOW_SECS)
        .expect("construct SQLite storage");
    let added: Vec<String> =
        estate_file_ids(&estates).into_iter().filter(|id| !before.contains(id)).collect();
    assert_eq!(added.len(), 1, "one provision adds one estate file, got {added:?}");
    let id = added.into_iter().next().expect("one added file");
    drop(store);
    drop(storage);
    drop(admin);

    let file = estates.join(format!("{id}.sqlite"));
    assert_ne!(
        first_16_bytes(&file),
        SQLITE_MAGIC.to_vec(),
        "a bare engine's new SQLite estate must be ciphertext, not plaintext SQLite"
    );
    let key = std::fs::read(install_key_path(&estates)).expect("the directory key exists");
    assert_eq!(key.len(), 32, "the directory key is 32 bytes");
    let uuid = uuid::Uuid::parse_str(&id).expect("the estate file id is a uuid");
    let mut config = EstateConfiguration::new(
        uuid,
        BackendConfiguration::Sqlite {
            path: file.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    config.encryption_config = EstateEncryptionConfig::full_database_with_key(key);
    drop(SqliteStorage::new(config).expect("the new estate opens with the directory key"));

    remove_key_backup(&estates);
    std::fs::remove_dir_all(&root).expect("remove scratch root");
}
