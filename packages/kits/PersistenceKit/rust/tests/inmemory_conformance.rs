// codechi:test zit
// Validates the backend-agnostic conformance suite against the InMemory
// backend. The same suite gates the SQLite and PostgreSQL backends.

use crate::conformance;

use conformance::{
    count_grouped_fixtures, nine_operation_ladder_fixtures, populated_drop_fixtures, run_all,
    short_ladder_stamp_fixtures, vector_fixtures, Factory,
};
use persistence_kit::schema_migrations_seam::inmemory_run_admitted_ladder;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use uuid::Uuid;

#[test]
fn inmemory_conformance() {
    let factory: Factory =
        Box::new(|| Box::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Box<dyn Storage>);
    run_all("InMemory", &factory);
    vector_fixtures("InMemory", &factory);
    for fixture in [populated_drop_fixtures::<InMemoryStorage>, nine_operation_ladder_fixtures, short_ladder_stamp_fixtures] {
        fixture("InMemory", &InMemoryStorage::with_estate(Uuid::new_v4()), inmemory_run_admitted_ladder);
    }
}

#[test]
fn inmemory_bitmap_cast() {
    conformance::bitmap_cast(&InMemoryStorage::with_estate(Uuid::new_v4()));
}

#[test]
fn inmemory_is_text() {
    conformance::is_text("InMemory", &InMemoryStorage::with_estate(Uuid::new_v4()));
}

#[test]
fn inmemory_count_grouped() {
    let factory: Factory =
        Box::new(|| Box::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Box<dyn Storage>);
    count_grouped_fixtures("InMemory", &factory);
}
