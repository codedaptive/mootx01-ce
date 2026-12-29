//! Shared setup for the schema-ledger-version suite: the kits, schemas and stores.

use crate::common::{ScratchDir, Scratched};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::{EstateCacheConfig, PostgresStorage};
use uuid::Uuid;

/// The kit every case opens or reads.
pub(super) const KIT: &str = "k";

/// A kit that has no row in a present ledger.
pub(super) const OTHER_KIT: &str = "b";

/// A kit whose open only creates the ledger, so a raw row can be added beside it.
pub(super) const SETUP_KIT: &str = "setup";

/// The error text for a stored version that is not an integer (contract rule 3),
/// the same text Swift's `strictLedgerVersion` throws.
pub(super) const NOT_AN_INTEGER_TEXT: &str =
    "_storagekit_migrations.version for kit k is not an integer: stored as TEXT";

// ─────────────────────────────────────────────────────────────────
// Shared helpers
// ─────────────────────────────────────────────────────────────────

/// A table with a text key and an integer column.
fn table(name: &str) -> TableDeclaration {
    TableDeclaration::new(
        name,
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::int("n")],
        vec!["id".to_string()],
    )
}

/// Kit `k` at `version` with one table `t`.
pub(super) fn schema_with_t(version: i32) -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, version, vec![table("t")])
}

/// Kit `k` at version 1 declaring a table whose name `validate_table_names`
/// refuses, so `open` and `migrate` stop before any DDL.
pub(super) fn invalid_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, 1, vec![table("a.b")])
}

/// A SQLite storage over `path`, with the present-read cache off.
pub(super) fn sqlite_at(path: &str) -> SqliteStorage {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    config.cache_config = EstateCacheConfig::disabled();
    SqliteStorage::new(config).expect("sqlite storage")
}

/// A SQLite storage in a scratch directory it owns.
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
