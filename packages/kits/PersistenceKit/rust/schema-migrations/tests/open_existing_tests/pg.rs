// codechi:test zit

use crate::common::TestDatabase;
use persistence_kit::Storage;
use super::support::*;
use super::support_registration::*;
use super::support_assertions::*;


#[test]
fn pg_open_existing_then_a_later_hop_drops_the_table() {
    let Some(db) = TestDatabase::from_env("pg_open_existing_drop") else { return };
    write_legacy_estate(&storage_at(&db));

    let reader = storage_at(&db);
    reader.open_existing(&legacy_at(3)).expect("the frozen declaration registers read-only");
    assert_later_hop_drops_the_registered_table(&reader, crate::admitted::pg);
}
