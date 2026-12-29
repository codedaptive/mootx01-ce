//! Shared setup for the table_exists suite: the kits, DDL, tables and stores.

use crate::common::{ScratchDir, Scratched};
use persistence_kit::error::StorageError;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, SchemaOperation, TableDeclaration};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::{EstateCacheConfig, PostgresStorage};
use uuid::Uuid;

/// The kit that declares the table `t`.
pub(super) const KIT: &str = "tx";

/// A second kit. It runs the hops that change objects the first kit does not
/// name in its own declaration.
pub(super) const OTHER_KIT: &str = "tx_other";

/// A table that no declaration names, created by a raw statement.
pub(super) const RAW_T_DDL: &str = r#"CREATE TABLE "raw_t" ("id" TEXT NOT NULL, PRIMARY KEY ("id"))"#;

/// A view. It is not a base table.
pub(super) const VIEW_V_DDL: &str = r#"CREATE VIEW "v" AS SELECT 1 AS "x""#;

/// An index on the declared table `t`. It is not a base table.
pub(super) const INDEX_T_ID_DDL: &str = r#"CREATE INDEX "idx_t_id" ON "t" ("id")"#;

/// A temp table named `s`. It lives in the temp schema, not in `main`.
pub(super) const TEMP_S_DDL: &str = r#"CREATE TEMP TABLE "s" ("id" TEXT)"#;

// ─────────────────────────────────────────────────────────────────
// Shared helpers
// ─────────────────────────────────────────────────────────────────

/// A table with a text key and an integer column. The name is the only thing
/// the cases vary.
pub(super) fn table(name: &str) -> TableDeclaration {
    TableDeclaration::new(
        name,
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::int("n")],
        vec!["id".to_string()],
    )
}

/// Kit `tx` at `version` with `tables`.
pub(super) fn schema(version: i32, tables: Vec<TableDeclaration>) -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, version, tables)
}

/// A `Custom` operation that runs `sql` on SQLite only.
pub(super) fn sqlite_only(sql: &str) -> SchemaOperation {
    SchemaOperation::Custom { sqlite: Some(sql.to_string()), postgresql: None }
}

/// The refusal for a name under the reserved prefix.
pub(super) fn reserved(name: &str) -> StorageError {
    StorageError::InvalidQuery { detail: format!("reserved table name: {name}") }
}

/// A SQLite storage over `path`, with the present-read cache off, so every
/// answer comes from the catalog.
fn sqlite_at(path: &str) -> SqliteStorage {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    config.cache_config = EstateCacheConfig::disabled();
    SqliteStorage::new(config).expect("sqlite storage")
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
