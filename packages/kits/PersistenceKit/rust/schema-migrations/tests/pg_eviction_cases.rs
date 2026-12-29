use super::*;

fn assert_note_gone(rows: &dyn RowStore, id: Uuid, what: &str) {
    let after = read_row(rows, id);
    assert!(
        !after.values.contains_key("note"),
        "{what}: the schema change must evict the warm row, but the read still carries \
         the dropped note column: {:?}",
        after.values
    );
    assert_eq!(
        after.values.get("val"),
        Some(&TypedValue::Text("kept".to_string())),
        "{what}: the surviving val column still reads"
    );
}

#[test]
fn migrate_drop_column_evicts_cached_row_postgres() {
    let Some(db) = TestDatabase::from_env("migrate_drop_column_evicts_cached_row_postgres") else {
        return;
    };
    let estate = Uuid::new_v4();
    let id = Uuid::new_v4();
    let warm = seed_then_warm(&db, estate, id);

    crate::admitted::pg(&warm, &items_v2()).expect("migrate v1 to v2: drop note");

    assert_note_gone(&*warm.row_store(), id, "postgres migrate");
}

#[test]
fn migrate_failure_after_committed_hop_evicts_cached_row_postgres() {
    let Some(db) =
        TestDatabase::from_env("migrate_failure_after_committed_hop_evicts_cached_row_postgres")
    else {
        return;
    };
    let estate = Uuid::new_v4();
    let id = Uuid::new_v4();
    let warm = seed_then_warm(&db, estate, id);

    let failed = crate::admitted::pg(&warm, &items_v3_broken());
    assert!(
        failed.is_err(),
        "the 2 -> 3 hop targets no_such_table and must fail; got {failed:?}"
    );

    assert_note_gone(&*warm.row_store(), id, "postgres failed migrate");
}

#[test]
fn open_schema_migration_evicts_cached_row_postgres() {
    let Some(db) = TestDatabase::from_env("open_schema_migration_evicts_cached_row_postgres") else {
        return;
    };
    let estate = Uuid::new_v4();
    let id = Uuid::new_v4();
    let warm = seed_then_warm(&db, estate, id);

    crate::admitted::pg(&warm, &items_v2())
        .expect("open at v2 runs the 1 -> 2 DropColumn hop");

    assert_note_gone(&*warm.row_store(), id, "postgres open-time migration");
}
