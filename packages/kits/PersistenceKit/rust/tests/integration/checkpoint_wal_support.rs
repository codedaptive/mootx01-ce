use crate::common::ScratchDir;
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, EstateEncryptionConfig,
    InstallKeyBackup, SchemaDeclaration, SqliteStorage, Storage, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

// Adapted from admission_open_tests/ (`support.rs`, `fixture_support.rs`, `file_support.rs`): config, schema, row, admitted; open_storage is new here.
pub(crate) fn config(scratch: &ScratchDir) -> EstateConfiguration {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: scratch.file("estate.sqlite"), busy_timeout_secs: 5.0 },
    ).with_install_key_backup(InstallKeyBackup::Directory(scratch.path().join("backup")));
    config.encryption_config = EstateEncryptionConfig::plaintext();
    config.cache_config = persistence_kit::EstateCacheConfig::disabled();
    config
}

pub(crate) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new("checkpoint_wal", 1, vec![TableDeclaration::new(
        "items",
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("val")],
        vec!["id".to_string()],
    )])
}

pub(crate) fn row(id: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Text(id.into())),
        ("val".to_string(), TypedValue::Text("committed".into())),
    ])
}

pub(crate) fn open_storage(scratch: &ScratchDir) -> SqliteStorage {
    let storage = SqliteStorage::new(config(scratch)).expect("construct storage");
    storage.open(&schema()).expect("open schema");
    storage
}

pub(crate) fn admitted(scratch: &ScratchDir) -> SqliteStorage {
    let storage = open_storage(scratch);
    storage.row_store().insert("items", row("seed")).expect("seed fixture");
    storage.close().expect("close fixture");
    drop(storage);
    SqliteStorage::admit(config(scratch)).expect("admit fixture").expect("estate exists")
}
