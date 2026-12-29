//! Shared setup for the open_existing suite: the kits, the legacy estate and the stores.

use crate::common::sqlite_at::sqlite_at;
use crate::common::{ScratchDir, Scratched};
use std::collections::BTreeMap;
use persistence_kit::error::StorageError;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{
    ColumnDeclaration, SchemaDeclaration, TableDeclaration,
};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::types::TypedValue;
use persistence_kit::{PostgresStorage, Storage};
use uuid::Uuid;

/// The kit whose declaration `open_existing` registers. Its ledger row is
/// stamped at version 3.
pub(super) const KIT: &str = "legacy";

/// The kit that creates `legacy` with raw SQL in the legacy estate.
pub(super) const SETUP_KIT: &str = "setup";

/// A kit that registers `legacy` with a layout of its own, for the cross-kit
/// case.
pub(super) const OWNER_KIT: &str = "legacy_owner";

/// The raw DDL that creates `legacy(id TEXT, body TEXT)`. The same text runs on
/// SQLite and on PostgreSQL.
pub(super) const LEGACY_DDL: &str =
    r#"CREATE TABLE "legacy" ("id" TEXT NOT NULL, "body" TEXT, PRIMARY KEY ("id"))"#;

/// The raw seed that gives the reads a row to decode.
const LEGACY_SEED: &str = r#"INSERT INTO "legacy" ("id", "body") VALUES ('row-1', 'hello legacy')"#;

/// The body the seed writes.
pub(super) const BODY: &str = "hello legacy";

// ─────────────────────────────────────────────────────────────────
// Shared helpers
// ─────────────────────────────────────────────────────────────────

/// The legacy table as kit `legacy` declares it: a text id and a text body.
pub(super) fn legacy_table() -> TableDeclaration {
    TableDeclaration::new(
        "legacy",
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("body")],
        vec!["id".to_string()],
    )
}

/// Kit `legacy` at `version`, declaring `legacy`.
pub(super) fn legacy_at(version: i32) -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, version, vec![legacy_table()])
}

/// Kit `legacy` at `version` with no declared table. It stamps the version and
/// creates nothing.
pub(super) fn stamp_legacy(version: i32) -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, version, vec![])
}

pub(super) fn write_legacy_estate(storage: &impl crate::common::fixture_sql::FixtureSql) {
    storage.seed_sql(&format!("{LEGACY_DDL}; {LEGACY_SEED}"));
    storage.open(&stamp_legacy(3)).expect("kit legacy is stamped at 3");
}

pub(super) fn requires_migration(stored_version: i32, declared_version: i32) -> StorageError {
    StorageError::FrozenSchemaRequiresMigration { kit_id: KIT.to_string(), stored_version, declared_version }
}

/// The refusal for a declared table, or column type, the estate does not hold.
pub(super) fn incomplete(table: &str) -> StorageError {
    StorageError::ConstraintViolation { detail: format!("frozen schema is incomplete: {table}") }
}

/// The row the InMemory case writes through the row store.
pub(super) fn seed_row() -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Text("row-1".to_string())),
        ("body".to_string(), TypedValue::Text(BODY.to_string())),
    ])
}

/// A SQLite storage in a scratch directory it owns. The directory is removed
/// when the value drops, after the storage closes its connection.
pub(super) fn sqlite_scratch(tag: &str) -> Scratched<SqliteStorage> {
    let dir = ScratchDir::new(tag);
    let path = dir.file("estate.sqlite");
    Scratched::new(sqlite_at(&path), dir)
}

pub(super) fn inmemory() -> InMemoryStorage {
    InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory))
}

/// A PostgreSQL storage on `url`. Each test passes its own database.
pub(super) fn storage_at(url: &str) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("connect postgres")
}
