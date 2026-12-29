use super::support_existing_store_kits::*;
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;

#[test]
fn inmemory_new_kit_creates() {
    check_new_kit_creates(&InMemoryStorage::with_estate(Uuid::new_v4()));
}

#[test]
fn inmemory_tables_without_row_refuses() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    check_tables_without_row_refuses(&storage, || inmemory_observed(&storage));
}

#[test]
fn inmemory_higher_version_refuses() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    check_higher_version_refuses(&storage, || inmemory_observed(&storage));
}

#[test]
fn inmemory_open_existing_never_creates() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    check_open_existing_never_creates(&storage, || inmemory_observed(&storage));
}

#[test]
fn inmemory_open_runs_no_ladder() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    check_open_runs_no_ladder(&storage, || inmemory_observed(&storage));
}
