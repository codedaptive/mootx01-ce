// codechi:test zit

use crate::schema_migrations_seam::inmemory_run_admitted_ladder;
use super::*;


#[test]
fn migrate_failure_after_committed_hop_evicts_cached_row_inmemory() {
    let storage = InMemoryStorage::new(inmemory_config());
    let id = Uuid::new_v4();
    let (rows, _hot) = open_seed_warm(&storage, id);

    let failed = inmemory_run_admitted_ladder(&storage, &items_v3_broken());
    assert!(
        failed.is_err(),
        "the 2 -> 3 hop targets no_such_table and must fail; got {failed:?}"
    );
    let base = storage.base_rows();
    assert!(
        !read_row(&*base, id).values.contains_key("note"),
        "precondition: the 1 -> 2 DropColumn committed before the 2 -> 3 hop failed"
    );

    assert_note_gone(&*rows, id, "inmemory failed migrate");
}
