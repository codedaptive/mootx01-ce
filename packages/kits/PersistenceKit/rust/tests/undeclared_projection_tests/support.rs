//! Shared fixtures for the projection tests: the vectors, the `items` table, its rows, one estate per backend.

use crate::common;
use std::collections::HashSet;
use common::items_schema::items_schema;
use common::rows::rows;
use common::TestDatabase;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, EstateCacheConfig, EstateConfiguration, PostgresStorage, Storage,
    ESTATE_SCHEMA_NAME,
};
use uuid::Uuid;

/// The name no declaration holds. The physical `items` table of the SQLite and
/// PostgreSQL fixtures holds it too, outside the declaration.
pub(super) const UNDECLARED: &str = "ghost";

/// The projection every refusal test names: one declared column, then the
/// undeclared one, so a refusal must name the second and not the first.
pub(super) const COLUMNS: [&str; 2] = ["label", UNDECLARED];

/// The declared-column projection used by the row-store twins.
pub(super) const DECLARED_ONLY: [&str; 2] = ["id", "label"];

/// The pinned refusal text for `items.ghost` (S-190, the same in both ports).
pub(super) const REFUSAL_TEXT: &str = "projected read refused: table items does not declare column ghost";

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

/// A PostgreSQL estate on a database of the case's own, with `items`, its two
/// rows, and the undeclared name physically present (as `sqlite_estate`).
pub(super) fn postgres_estate(db: &TestDatabase) -> PostgresStorage {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: db.url().to_string(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    );
    config.cache_config = EstateCacheConfig::disabled();
    let storage = PostgresStorage::new(config).expect("connect postgres");
    storage.open(&items_schema()).expect("open schema");
    for row in rows() {
        storage.row_store().insert("items", row).expect("insert");
    }
    let mut client = postgres::Client::connect(db.url(), postgres::NoTls).expect("raw client");
    client
        .batch_execute(&format!(
            r#"ALTER TABLE "{ns}"."items" ADD COLUMN "ghost" TEXT; UPDATE "{ns}"."items" SET "ghost" = 'g'"#,
            ns = ESTATE_SCHEMA_NAME
        ))
        .expect("add the undeclared column physically");
    storage
}

/// An InMemory estate with `items` and its two rows.
pub(super) fn inmemory_estate() -> InMemoryStorage {
    let storage =
        InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory));
    storage.open(&items_schema()).expect("open schema");
    for row in rows() {
        storage.row_store().insert("items", row).expect("insert");
    }
    storage
}

/// The declared names of `items`: `id` and `label`.
pub(super) fn declared() -> HashSet<String> {
    ["id", "label"].iter().map(|s| s.to_string()).collect()
}

/// A column list from string literals.
pub(super) fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}
