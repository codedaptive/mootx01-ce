use super::existing_store_kits_support::*;
use super::pg_layout_snapshot::pg_snapshot;
use super::storage_layout_ledger_support::pg_at;
use crate::common::TestDatabase;

#[test]
fn new_kit_creates() {
    let Some(db) = TestDatabase::from_env("pg_new_kit_creates") else { return };
    check_new_kit_creates(&pg_at(db.url()));
}

#[test]
fn tables_without_row_refuses() {
    let Some(db) = TestDatabase::from_env("pg_tables_without_row") else { return };
    check_tables_without_row_refuses(&pg_at(db.url()), || pg_snapshot(db.url()));
}

#[test]
fn higher_version_refuses() {
    let Some(db) = TestDatabase::from_env("pg_higher_version") else { return };
    check_higher_version_refuses(&pg_at(db.url()), || pg_snapshot(db.url()));
}

#[test]
fn open_existing_never_creates() {
    let Some(db) = TestDatabase::from_env("pg_open_existing_never_creates") else { return };
    check_open_existing_never_creates(&pg_at(db.url()), || pg_snapshot(db.url()));
}
