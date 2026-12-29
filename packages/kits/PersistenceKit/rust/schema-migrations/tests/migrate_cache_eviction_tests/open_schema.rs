// codechi:test zit
use super::*;


#[test]
fn open_schema_migration_evicts_cached_row_sqlite() {
    let dir = ScratchDir::new("pk_open_evict");
    let storage = SqliteStorage::new(sqlite_config(&dir)).expect("open sqlite storage");
    let id = Uuid::new_v4();
    let (rows, _hot) = open_seed_warm(&storage, id);

    crate::admitted::sqlite(&storage, &items_v2())
        .expect("open at v2 runs the 1 -> 2 DropColumn hop");

    assert_note_gone(&*rows, id, "sqlite open-time migration");
}

