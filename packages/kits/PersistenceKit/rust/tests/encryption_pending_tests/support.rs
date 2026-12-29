//! Setup for the encryption-pending tests: the schema, scratch paths, the open and the plaintext and keyed estate fixtures.

use super::*;

pub(super) const PLAINTEXT_MAGIC: &[u8; 16] = b"SQLite format 3\0";

pub(super) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "EncryptionPending",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("val")],
            vec!["id".to_string()],
        )],
    )
}

/// The backup folder inside the scratch directory: a sibling of the estate
/// directory, so it is never an entry of the key directory.
pub(super) fn backup_in(scratch: &ScratchDir) -> InstallKeyBackup {
    InstallKeyBackup::Directory(scratch.path().join("backup"))
}

/// The estate directory inside the scratch directory.
pub(super) fn estates_in(scratch: &ScratchDir) -> PathBuf {
    let dir = scratch.path().join("estates");
    std::fs::create_dir_all(&dir).expect("create estates dir");
    dir
}

pub(super) fn config(path: &Path, backup: &InstallKeyBackup, encryption: EstateEncryptionConfig) -> EstateConfiguration {
    let mut config = EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    )
    .with_install_key_backup(backup.clone());
    config.encryption_config = encryption;
    config
}

pub(super) fn open(path: &Path, backup: &InstallKeyBackup, encryption: EstateEncryptionConfig) -> SqliteStorage {
    let storage = SqliteStorage::new(config(path, backup, encryption)).expect("open sqlite storage");
    storage.open(&schema()).expect("open schema");
    storage
}

pub(super) fn insert(storage: &SqliteStorage, id: &str, val: &str) {
    let mut row = BTreeMap::new();
    row.insert("id".to_string(), TypedValue::Text(id.into()));
    row.insert("val".to_string(), TypedValue::Text(val.into()));
    storage.row_store().insert("items", row).expect("insert");
}

pub(super) fn val(storage: &SqliteStorage, id: &str) -> Option<String> {
    let rows = storage
        .row_store()
        .query(
            "items",
            Some(&StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Text(id.into()))),
            &[],
            Some(1),
            None,
        )
        .expect("query");
    match rows.first().and_then(|r| r.get("val")) {
        Some(TypedValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

pub(super) fn header(path: &Path) -> Vec<u8> {
    let bytes = std::fs::read(path).expect("read estate file");
    bytes[..bytes.len().min(16)].to_vec()
}

/// Make a plaintext estate at `path` holding one row, opened with no key.
pub(super) fn plaintext_estate(path: &Path, backup: &InstallKeyBackup) {
    let s = open(path, backup, EstateEncryptionConfig::plaintext());
    insert(&s, "a", "before");
    assert!(!s.encryption_pending());
    s.close().expect("close");
    assert_eq!(header(path), PLAINTEXT_MAGIC.to_vec());
}

/// Make an estate under the install key at `path`, holding one row.
pub(super) fn keyed_estate(dir: &Path, path: &Path, backup: &InstallKeyBackup) {
    create_install_key(dir, backup).expect("create install key");
    let s = open(path, backup, EstateEncryptionConfig::plaintext());
    insert(&s, "a", "secret");
    s.close().expect("close");
    assert_ne!(header(path), PLAINTEXT_MAGIC.to_vec());
}
