use crate::common::TestDatabase;
use crate::migrate_schema_contract_support::assert_hop;
use crate::support::{pg_at, sqlite_at, ScratchDir};
use persistence_kit::test_support::BlockHandleOnlyStorage;
use std::sync::Arc;

#[test]
fn migrate_schema_hops_sqlite() {
    let dir = ScratchDir::new("migrate_schema_sqlite");
    assert_hop(&sqlite_at(&dir.file()));
}

#[test]
fn migrate_schema_hops_wrapped_sqlite() {
    let dir = ScratchDir::new("migrate_schema_wrapped_sqlite");
    assert_hop(&BlockHandleOnlyStorage::new(Arc::new(sqlite_at(&dir.file()))));
}

#[test]
fn migrate_schema_hops_postgres() {
    let Some(db) = TestDatabase::from_env("migrate_schema_postgres") else { return };
    assert_hop(&pg_at(db.url()));
}

#[test]
fn migrate_schema_refusals_sqlite() {
    let dir = ScratchDir::new("migrate_refused_sqlite");
    crate::migrate_schema_contract_support::assert_admitted_refusals(&sqlite_at(&dir.file()));
}

#[test]
fn migrate_schema_refusals_postgres() {
    let Some(db) = TestDatabase::from_env("migrate_refused_pg") else { return };
    crate::migrate_schema_contract_support::assert_admitted_refusals(&pg_at(db.url()));
}
