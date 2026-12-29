// codechi:test zit

use crate::schema_migrations_seam::inmemory_run_admitted_ladder;
use super::*;


#[test]
fn inventory_snapshot_after_drop_column_returns_new_shape_inmemory() {
    let storage = InMemoryStorage::new(inmemory_config());
    assert_inventory_snapshot_after_drop_column(&storage, |v2| {
        inmemory_run_admitted_ladder(&storage, v2).expect("drop legacy from drawers and nodes")
    });
}

#[test]
fn migrate_drop_column_evicts_cached_row_inmemory() {
    let storage = InMemoryStorage::new(inmemory_config());
    let id = Uuid::new_v4();
    let (rows, _hot) = open_seed_warm(&storage, id);

    inmemory_run_admitted_ladder(&storage, &items_v2())
        .expect("migrate v1 to v2: drop note");

    assert_note_gone(&*rows, id, "inmemory migrate");
}
