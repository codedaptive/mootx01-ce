use crate::admitted::{pg, sqlite};
use crate::common::{uncached_sqlite_storage, TestDatabase};
use crate::ladder::{nine_operation_ladder_fixtures, populated_drop_fixtures, short_ladder_stamp_fixtures};
use persistence_kit::{PostgresStorage, SqliteStorage};

#[test]
fn sqlite_ladder_conformance() {
    for fixture in [nine_operation_ladder_fixtures::<SqliteStorage>, short_ladder_stamp_fixtures, populated_drop_fixtures] {
        let storage = uncached_sqlite_storage!();
        fixture("SQLite", &storage, sqlite);
    }
}

#[test]
fn postgres_ladder_conformance() {
    for fixture in [nine_operation_ladder_fixtures::<PostgresStorage>, short_ladder_stamp_fixtures, populated_drop_fixtures] {
        let Some(db) = TestDatabase::from_env("pg_ladder_conformance") else { return };
        fixture("PostgreSQL", &crate::ledger_support::pg_at(db.url()), pg);
    }
}
