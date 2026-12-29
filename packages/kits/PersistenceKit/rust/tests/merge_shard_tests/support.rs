//! Shared fixtures for the merge-shard tests: schema, temp dirs, estates, shard writers.

use persistence_kit::{
    BackendConfiguration, Column, ColumnDeclaration, EstateConfiguration, EstateEncryptionConfig,
    InstallKeyBackup, SchemaDeclaration, SqliteStorage, Storage, StoragePredicate, TableDeclaration,
    TypedValue,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// The copy statement every case uses: the estate and the shard share the
/// `items` table, so one INSERT .. SELECT moves the shard's rows across.
pub(super) const COPY_ITEMS: &str = "INSERT OR REPLACE INTO items (id, val) SELECT id, val FROM shard.items ORDER BY id";

pub(super) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "merge-shard",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("val")],
            vec!["id".to_string()],
        )],
    )
}

/// A temp directory removed on drop.
pub(super) struct TempDir(pub(super) PathBuf);

impl TempDir {
    pub(super) fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("merge-shard-{tag}-{}", Uuid::new_v4()));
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

pub(super) fn key_backup(dir: &Path) -> InstallKeyBackup {
    InstallKeyBackup::Directory(dir.join("key-backup"))
}

pub(super) fn sqlite_at(path: &str) -> SqliteStorage {
    let storage = SqliteStorage::new(
        EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
        )
        .with_install_key_backup(key_backup(
            Path::new(path).parent().expect("an estate path inside a test directory"),
        )),
    )
    .expect("open sqlite storage");
    storage.open(&schema()).expect("open schema");
    storage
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

/// Write a shard at `path` holding `rows` (id, val). The shard is a storage
/// of its own over the same schema, so a sibling `db.key` keys it exactly as
/// it keys the estate.
pub(super) fn write_shard(path: &str, rows: &[(&str, &str)]) {
    let shard = sqlite_at(path);
    for (id, v) in rows {
        shard.row_store().insert("items", row(id, v)).unwrap();
    }
    shard.close().unwrap();
}

pub(super) fn count_items(storage: &dyn Storage) -> usize {
    storage.row_store().query("items", None, &[], None, None).unwrap().len()
}

/// True when the file starts with the plaintext SQLite header; an encrypted
/// SQLCipher file does not.
pub(super) fn is_plaintext_sqlite(path: &Path) -> bool {
    let bytes = std::fs::read(path).unwrap();
    bytes.starts_with(b"SQLite format 3\0")
}

/// The shard DDL the writer tests use: the estate's `items` table.
pub(super) const SHARD_DDL: &str = r#"CREATE TABLE "items" ("id" TEXT PRIMARY KEY NOT NULL, "val" TEXT)"#;

pub(super) fn keyed_estate(path: &str, key: &[u8]) -> SqliteStorage {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    config.encryption_config = EstateEncryptionConfig::full_database_with_key(key.to_vec());
    let storage = SqliteStorage::new(config).expect("open keyed sqlite storage");
    storage.open(&schema()).expect("open schema");
    storage
}
