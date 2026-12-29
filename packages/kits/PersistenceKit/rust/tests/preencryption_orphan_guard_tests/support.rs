//! Shared fixtures for the orphan-guard tests: names, schema, backup, configurations, planted files.

use crate::common;
use common::ScratchDir;
use persistence_kit::{
    BackendConfiguration, Column, ColumnDeclaration, EstateConfiguration, EstateEncryptionConfig,
    InstallKeyBackup, SchemaDeclaration, SqliteStorage, Storage, StoragePredicate, TableDeclaration,
    TypedValue,
};
use std::path::{Path, PathBuf};

/// The estate file name inside the estates directory.
pub(super) const ESTATE_NAME: &str = "estate.sqlite";

/// The aside the swap leaves beside the estate file: `<estate>.pre-encryption`.
pub(super) const ESTATE_ASIDE_NAME: &str = "estate.sqlite.pre-encryption";

/// The WAL sibling of the estate file. SQLite reads it when it opens the estate, so
/// a zero-length estate with a non-empty WAL is not a new database: it classifies
/// `Ciphertext` rather than `Empty`.
pub(super) const ESTATE_WAL_NAME: &str = "estate.sqlite-wal";

/// The shard file name the shard cases use.
pub(super) const SHARD_NAME: &str = "shard.sqlite";

/// The aside a shard path would have: `<shard>.pre-encryption`.
pub(super) const SHARD_ASIDE_NAME: &str = "shard.sqlite.pre-encryption";

/// The copy statement the merge cases run. The estate and the shard share the
/// `items` table, so one INSERT .. SELECT moves the shard's rows across.
pub(super) const COPY_ITEMS: &str =
    "INSERT OR REPLACE INTO items (id, val) SELECT id, val FROM shard.items ORDER BY id";

pub(super) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "preencryption-orphan-guard",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("val")],
            vec!["id".to_string()],
        )],
    )
}

/// The install-key backup folder: a sibling of the estates directory, inside the
/// scratch directory. A scratch location keeps the backup record out of `$HOME`.
pub(super) fn backup_in(scratch: &ScratchDir) -> InstallKeyBackup {
    InstallKeyBackup::Directory(scratch.path().join("backup"))
}

/// The estates directory, `<scratch>/estates`, created empty.
pub(super) fn estates_in(scratch: &ScratchDir) -> PathBuf {
    let dir = scratch.path().join("estates");
    std::fs::create_dir_all(&dir).expect("create estates dir");
    dir
}

/// A configuration for the SQLite estate at `path`, with the given encryption and
/// the scratch install-key backup. The configuration is built the way the
/// encryption-pending cases build theirs, so the two suites read alike.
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

/// A plaintext estate at `dir/estate.sqlite`, opened through a normal open (no
/// orphan beside it) with the schema applied.
pub(super) fn open_plaintext_estate(dir: &Path, backup: &InstallKeyBackup) -> SqliteStorage {
    let storage = SqliteStorage::new(config(&dir.join(ESTATE_NAME), backup, EstateEncryptionConfig::plaintext()))
        .expect("open a plaintext estate");
    storage.open(&schema()).expect("open schema");
    storage
}

/// Plant the orphan's aside: a file named `aside_name` in `dir`, holding bytes.
/// The canonical name is left absent by the callers. Returns the aside's path.
pub(super) fn plant_aside(dir: &Path, aside_name: &str) -> PathBuf {
    let aside = dir.join(aside_name);
    std::fs::write(&aside, b"orphan").unwrap_or_else(|e| panic!("write {aside:?}: {e}"));
    aside
}

/// Plant a zero-length regular file at `dir/name`: the state a new database has
/// before its first write, which the R-123 vectors exercise. Returns its path.
pub(super) fn plant_empty_canonical(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::File::create(&path).unwrap_or_else(|e| panic!("create {path:?}: {e}"));
    path
}

/// The text of the `val` column for row `id`, or `None` when the row is absent.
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
        .expect("query");
    match rows.first().and_then(|r| r.get("val")) {
        Some(TypedValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}
