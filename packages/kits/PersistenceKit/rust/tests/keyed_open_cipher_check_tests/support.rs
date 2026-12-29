//! Setup for the cipher-check vectors: the scratch directory, keys, configurations, schema and rows.

use super::*;

/// The copy statement: the estate and the shard share the `items` table.
pub(super) const COPY_ITEMS: &str = "INSERT OR REPLACE INTO items (id, val) SELECT id, val FROM shard.items ORDER BY id";

/// The shard's table, as the merge tests create it.
pub(super) const SHARD_DDL: &str = r#"CREATE TABLE "items" ("id" TEXT PRIMARY KEY NOT NULL, "val" TEXT)"#;

/// A temp directory removed on drop.
pub(super) struct TempDir(pub(super) PathBuf);

impl TempDir {
    pub(super) fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("keyed-open-cipher-check-{tag}-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
    pub(super) fn file(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A 32-byte key, distinct per test.
pub(super) fn key_bytes(seed: u8) -> Vec<u8> {
    (0u8..32).map(|b| b.wrapping_mul(13).wrapping_add(seed)).collect()
}

/// Lowercase hex, the form a leaked key would take in an error message.
pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A SQLite configuration whose install-key backup stays in the test's directory.
pub(super) fn sqlite_configuration(path: &str) -> EstateConfiguration {
    EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    )
    .with_install_key_backup(InstallKeyBackup::Directory(
        Path::new(path).parent().unwrap().join("key-backup"),
    ))
}

/// A keyed FullDatabase configuration over the sqlite configuration above.
pub(super) fn keyed_configuration(path: &str, key: Vec<u8>) -> EstateConfiguration {
    let mut config = sqlite_configuration(path);
    config.encryption_config = EstateEncryptionConfig::full_database_with_key(key);
    config
}

pub(super) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "keyed-open-cipher-check",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("val")],
            vec!["id".to_string()],
        )],
    )
}

pub(super) fn row(id: &str, val: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Text(id.to_string())),
        ("val".to_string(), TypedValue::Text(val.to_string())),
    ])
}

pub(super) fn val(storage: &dyn Storage, id: &str) -> Option<String> {
    let rows = storage
        .row_store()
        .query(
            "items",
            Some(&StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Text(id.to_string()))),
            &[],
            Some(1),
            None,
        )
        .unwrap();
    match rows.first().and_then(|r| r.get("val")) {
        Some(TypedValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

pub(super) fn count_items(storage: &dyn Storage) -> usize {
    storage.row_store().query("items", None, &[], None, None).unwrap().len()
}

/// A keyed estate, opened and given the test schema.
pub(super) fn keyed_storage(path: &str, key: &[u8]) -> SqliteStorage {
    let storage = SqliteStorage::new(keyed_configuration(path, key.to_vec())).expect("the keyed estate opens");
    storage.open(&schema()).expect("open schema");
    storage
}
