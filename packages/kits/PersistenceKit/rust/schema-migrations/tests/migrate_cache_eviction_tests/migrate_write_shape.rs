// codechi:test zit

use super::*;


#[test]
fn uncached_preimages_after_drop_column_keep_changed_columns_sqlite() {
    for writer in ["update", "upsert"] {
        let dir = ScratchDir::new("pk_uncached_drop_preimage");
        let mut config = sqlite_config(&dir);
        config.cache_config = EstateCacheConfig::disabled();
        let storage = SqliteStorage::new(config).expect("open uncached sqlite storage");
        let v1 = SchemaDeclaration::new(
            KIT_ID,
            1,
            vec![TableDeclaration::new(
                "items",
                vec![
                    ColumnDeclaration::uuid("id"),
                    ColumnDeclaration::text("note").nullable(),
                    ColumnDeclaration::text("val"),
                ],
                vec!["id".to_string()],
            )],
        );
        storage.open(&v1).expect("open v1 with note between id and val");
        let rows = storage.row_store();
        let id = Uuid::new_v4();
        rows.insert("items", seed_row(id)).expect("seed row");
        let write = || match writer {
            "update" => rows
                .update(
                    "items",
                    BTreeMap::from([("val".to_string(), TypedValue::Text("kept".to_string()))]),
                    &id_predicate(id),
                )
                .map(|count| assert_eq!(count, 1, "the update matches the seeded row")),
            "upsert" => rows
                .upsert(
                    "items",
                    BTreeMap::from([
                        ("id".to_string(), TypedValue::Uuid(id)),
                        ("val".to_string(), TypedValue::Text("kept".to_string())),
                    ]),
                    &["id".to_string()],
                )
                .map(|_| ()),
            _ => unreachable!(),
        };
        write().expect("prime the preimage statement before DROP COLUMN");
        crate::admitted::sqlite(&storage, &items_v2()).expect("drop the middle note column");
        let changes = storage.observer()
            .observe("items", BTreeSet::from([StorageEvent::Update]))
            .expect("observe post-migration write");

        write().expect("repeat the same no-op write after DROP COLUMN");

        let change = changes.try_recv().expect("the write emits its notification synchronously");
        assert_eq!(change.row_key, Some(id));
        let changed = change.changed_columns.expect("the preimage supplies changed columns");
        assert!(changed.is_empty(), "{writer}: no values changed, but stamped {changed:?}");
        assert_note_gone(&*rows, id, writer);
    }
}

#[test]
fn unchanged_added_column_after_migration_has_no_changed_columns_sqlite() {
    for writer in ["update", "upsert"] {
        let dir = ScratchDir::new("pk_uncached_added_preimage");
        let mut config = sqlite_config(&dir);
        config.cache_config = EstateCacheConfig::disabled();
        let storage = SqliteStorage::new(config).expect("open uncached sqlite storage");
        assert!(storage.cache_for_test().is_none(), "row caching is disabled");
        let mut table = TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val").nullable()],
            vec!["id".to_string()],
        );
        let v2 = SchemaDeclaration::new(KIT_ID, 2, vec![table.clone()]);
        let added = ColumnDeclaration::text("added").nullable();
        table.columns.push(added.clone());
        let v3 = SchemaDeclaration::new(KIT_ID, 3, vec![table]).with_migrations(vec![Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![SchemaOperation::AddColumn {
                table: "items".to_string(),
                column: added,
            }],
        }]);
        storage.open(&v2).expect("open two-column v2 schema");
        let rows = storage.row_store();
        let id = Uuid::new_v4();
        let seed = BTreeMap::from([
            ("id".to_string(), TypedValue::Uuid(id)),
            ("val".to_string(), TypedValue::Text("kept".to_string())),
        ]);
        rows.insert("items", seed).expect("seed two-column row");
        let write = |mut values: BTreeMap<String, TypedValue>| match writer {
            "update" => rows
                .update("items", values, &id_predicate(id))
                .map(|count| assert_eq!(count, 1, "the update matches the seeded row")),
            "upsert" => {
                values.insert("id".to_string(), TypedValue::Uuid(id));
                rows.upsert("items", values, &["id".to_string()]).map(|_| ())
            }
            _ => unreachable!(),
        };
        write(BTreeMap::from([("val".to_string(), TypedValue::Text("kept".to_string()))]))
            .expect("prime the preimage statement before ADD COLUMN");
        crate::admitted::sqlite(&storage, &v3).expect("add nullable text column on the same connection");
        let changes = storage.observer()
            .observe("items", BTreeSet::from([StorageEvent::Update]))
            .expect("observe post-migration write");

        write(BTreeMap::from([("added".to_string(), TypedValue::Null)]))
            .expect("write the added column's unchanged NULL value");

        let change = changes.try_recv().expect("the write emits its notification synchronously");
        assert_eq!(change.row_key, Some(id));
        let changed = change.changed_columns.expect("the preimage supplies changed columns");
        assert!(changed.is_empty(), "{writer}: added NULL is unchanged, but stamped {changed:?}");
    }
}

#[test]
fn inventory_snapshot_after_drop_column_returns_new_shape_sqlite() {
    let dir = ScratchDir::new("pk_inventory_drop_shape");
    let storage = SqliteStorage::new(sqlite_config(&dir)).expect("open sqlite storage");
    assert_inventory_snapshot_after_drop_column(&storage, |v2| {
        crate::admitted::sqlite(&storage, v2).expect("drop legacy from drawers and nodes")
    });
}

