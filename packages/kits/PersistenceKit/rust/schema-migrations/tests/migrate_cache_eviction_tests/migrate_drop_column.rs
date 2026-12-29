// codechi:test zit

use super::*;


#[test]
fn migrate_drop_column_evicts_cached_row_sqlite() {
    let dir = ScratchDir::new("pk_migrate_evict_drop");
    let storage = SqliteStorage::new(sqlite_config(&dir)).expect("open sqlite storage");
    let id = Uuid::new_v4();
    let (rows, _hot) = open_seed_warm(&storage, id);

    crate::admitted::sqlite(&storage, &items_v2())
        .expect("migrate v1 to v2: drop note");

    assert_note_gone(&*rows, id, "sqlite migrate");
}

#[test]
fn uncached_read_after_drop_column_returns_new_shape_sqlite() {
    let dir = ScratchDir::new("pk_uncached_drop_shape");
    let (storage, rows, id) = open_uncached_seed(&dir);
    let predicate = id_predicate(id);
    let read = || rows.query("items", Some(&predicate), &[], None, None);
    let before = read().expect("prime prepared SELECT on the same connection");
    assert_eq!(before.len(), 1, "query: seeded row is present");
    assert_eq!(before[0].values, seed_row(id), "query: all three columns before migration");

    crate::admitted::sqlite(&storage, &items_v2()).expect("drop note on the same connection");

    let after = read().expect("read after DROP COLUMN through the same uncached path");
    assert_eq!(after.len(), 1, "query: migrated row is present");
    assert_exact_shape(&after[0], id, "query");
}

#[test]
fn projected_read_after_drop_column_returns_new_shape_sqlite() {
    let dir = ScratchDir::new("pk_projected_drop_shape");
    let (storage, rows, id) = open_uncached_seed(&dir);
    let predicate = id_predicate(id);
    let read = || rows.query_projected(
        "items", &["id", "val"], Some(&predicate), &[], None, None,
    );
    let before = read().expect("prime prepared projected SELECT on the same connection");
    assert_eq!(before.len(), 1, "projected: seeded row is present");
    assert_exact_shape(&before[0], id, "projected before migration");

    crate::admitted::sqlite(&storage, &items_v2()).expect("drop note on the same connection");

    let after = read().expect("read projected columns after DROP COLUMN");
    assert_eq!(after.len(), 1, "projected: migrated row is present");
    assert_exact_shape(&after[0], id, "projected after migration");
}

#[test]
fn skip_corrupt_read_after_drop_column_returns_new_shape_sqlite() {
    let projections: [Option<&[&str]>; 3] = [None, Some(&[]), Some(&["id", "val"])];
    for columns in projections {
        let dir = ScratchDir::new("pk_skip_corrupt_drop_shape");
        let (storage, rows, id) = open_uncached_seed(&dir);
        let predicate = id_predicate(id);
        let read = || match columns {
            None => rows.query_skip_corrupt("items", Some(&predicate), &[], None, None),
            Some(columns) => rows.query_projected_skip_corrupt(
                "items", columns, Some(&predicate), &[], None, None,
            ),
        };
        let (before, skipped) = read().expect("prime prepared skip-corrupt SELECT");
        assert_eq!(skipped, 0, "columns={columns:?}: no corrupt rows before migration");
        assert_eq!(before.len(), 1, "columns={columns:?}: seeded row is present");
        if columns.is_none_or(|columns| columns.is_empty()) {
            assert_eq!(before[0].values, seed_row(id), "columns={columns:?}: full row before migration");
        } else {
            assert_exact_shape(&before[0], id, "skip-corrupt projection before migration");
        }

        crate::admitted::sqlite(&storage, &items_v2()).expect("drop note on the same connection");

        let (after, skipped) = read().unwrap_or_else(|error| {
            panic!("columns={columns:?}: skip-corrupt read after DROP COLUMN: {error:?}")
        });
        assert_eq!(skipped, 0, "columns={columns:?}: no corrupt rows after migration");
        assert_eq!(after.len(), 1, "columns={columns:?}: migrated row is present");
        assert_exact_shape(&after[0], id, "skip-corrupt after migration");
    }
}
