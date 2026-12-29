// codechi:test zit
use super::*;


#[cfg(feature = "test-support")]
#[test]
fn foreign_ddl_waits_for_open_transaction() {
    use persistence_kit::dataset_store::DatasetSchema;
    for backend in BACKENDS {
        let fx = fixture(backend);
        let a_id = Uuid::new_v4();
        let second = SchemaDeclaration::new(
            "foreign-write-gate-ddl",
            1,
            vec![TableDeclaration::new(
                "ddl_items",
                vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val")],
                vec!["id".to_string()],
            )],
        );
        let dataset_id = Uuid::new_v4();
        let (a, opened, release) = held_transaction(&fx.storage, a_id, true);
        opened.recv().unwrap();
        let done = Arc::new(AtomicBool::new(false));
        let b = {
            let (storage, done, second) = (fx.storage.clone(), done.clone(), second.clone());
            thread::spawn(move || {
                storage.migrate(&second).unwrap();
                storage.rename_schema_kit("foreign-write-gate-ddl", "foreign-write-gate-ddl-renamed").unwrap();
                if matches!(backend, Backend::Sqlite) {
                    let datasets = storage.dataset_store().unwrap();
                    let schema = DatasetSchema {
                        columns: vec![ColumnDeclaration::text("name")],
                        primary_key_column: Some("name".to_string()),
                    };
                    datasets.create_dataset(dataset_id, &schema, &[]).unwrap();
                }
                done.store(true, Ordering::SeqCst);
            })
        };
        let finished_inside_a = finished_inside_bracket(&fx, &done);
        release.send(()).unwrap();
        assert!(a.join().unwrap().is_err(), "{backend:?}: A must roll back");
        b.join().unwrap();
        assert!(!finished_inside_a, "{backend:?}: foreign DDL completed while A's bracket was open");
        assert_eq!(fx.storage.current_schema_version_for("foreign-write-gate-ddl-renamed").unwrap(), 1,
            "{backend:?}: the foreign migration and rename must survive A's rollback");
        fx.storage.row_store().insert("ddl_items", row(Uuid::new_v4(), "after")).unwrap();
        assert_eq!(val(&fx.storage, a_id), None, "{backend:?}: A rolled back");
        if matches!(backend, Backend::Sqlite) {
            fx.storage.dataset_store().unwrap().drop_dataset(dataset_id).unwrap();
        }
    }
}

#[cfg(feature = "test-support")]
#[test]
fn each_ddl_call_waits_alone() {
    use persistence_kit::dataset_store::DatasetSchema;
    #[derive(Clone, Copy, Debug)]
    enum Call {
        Open,
        Migrate,
        Rename,
        CreateDataset,
        DropDataset,
        MergeShard,
    }
    let calls = [
        Call::Open,
        Call::Migrate,
        Call::Rename,
        Call::CreateDataset,
        Call::DropDataset,
        Call::MergeShard,
    ];
    for backend in BACKENDS {
        for call in calls {
            let sqlite_only =
                matches!(call, Call::CreateDataset | Call::DropDataset | Call::MergeShard);
            if sqlite_only && matches!(backend, Backend::InMemory) {
                continue;
            }
            let fx = fixture(backend);
            let kit = format!("ddl-alone-{call:?}");
            let second = SchemaDeclaration::new(
                &kit,
                1,
                vec![TableDeclaration::new(
                    "ddl_items",
                    vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val")],
                    vec!["id".to_string()],
                )],
            );
            let dataset_id = Uuid::new_v4();
            let dataset_schema = DatasetSchema {
                columns: vec![ColumnDeclaration::text("name")],
                primary_key_column: Some("name".to_string()),
            };
            let shard_row = Uuid::new_v4();
            let shard_path = fx._dir.as_ref().map(|d| d.file("shard.sqlite"));
            if let (Call::MergeShard, Some(path)) = (call, &shard_path) {
                let shard = SqliteStorage::new(EstateConfiguration::new(
                    Uuid::new_v4(),
                    BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 },
                ))
                .expect("open shard");
                shard.open(&schema()).expect("shard schema");
                shard.row_store().insert("items", row(shard_row, "shard")).unwrap();
                shard.close().unwrap();
            }
            match call {
                Call::Rename => fx.storage.migrate(&second).unwrap(),
                Call::DropDataset => fx.storage.dataset_store().unwrap().create_dataset(dataset_id, &dataset_schema, &[]).unwrap(),
                _ => {}
            }
            let a_id = Uuid::new_v4();
            let (a, opened, release) = held_transaction(&fx.storage, a_id, true);
            opened.recv().unwrap();
            let done = Arc::new(AtomicBool::new(false));
            let b = {
                let (storage, done, second, kit, schema, shard_path) = (
                    fx.storage.clone(),
                    done.clone(),
                    second.clone(),
                    kit.clone(),
                    dataset_schema.clone(),
                    shard_path.clone(),
                );
                thread::spawn(move || {
                    match call {
                        Call::Open => storage.open(&second).unwrap(),
                        Call::Migrate => storage.migrate(&second).unwrap(),
                        Call::Rename => {
                            storage.rename_schema_kit(&kit, &format!("{kit}-renamed")).unwrap();
                        }
                        Call::CreateDataset => storage.dataset_store().unwrap().create_dataset(dataset_id, &schema, &[]).unwrap(),
                        Call::DropDataset => storage.dataset_store().unwrap().drop_dataset(dataset_id).unwrap(),
                        Call::MergeShard => storage
                            .merge_shard(
                                &shard_path.expect("sqlite fixture dir"),
                                &["INSERT INTO items (id, val) SELECT id, val FROM shard.items".to_string()],
                            )
                            .unwrap(),
                    }
                    done.store(true, Ordering::SeqCst);
                })
            };
            let finished_inside_a = finished_inside_bracket(&fx, &done);
            release.send(()).unwrap();
            assert!(a.join().unwrap().is_err(), "{backend:?} {call:?}: A must roll back");
            b.join().unwrap();
            assert!(!finished_inside_a, "{backend:?} {call:?}: completed while A's bracket was open");
            assert_eq!(val(&fx.storage, a_id), None, "{backend:?} {call:?}: A rolled back: its row must be absent");
            match call {
                Call::Open | Call::Migrate => {
                    assert_eq!(fx.storage.current_schema_version_for(&kit).unwrap(), 1, "{backend:?} {call:?}")
                }
                Call::Rename => assert_eq!(
                    fx.storage.current_schema_version_for(&format!("{kit}-renamed")).unwrap(),
                    1,
                    "{backend:?}: the rename must survive A's rollback"
                ),
                Call::CreateDataset => fx
                    .storage
                    .dataset_store()
                    .unwrap()
                    .append_rows(dataset_id, &[BTreeMap::from([("name".to_string(), TypedValue::Text("after".into()))])])
                    .unwrap(),
                Call::DropDataset => assert!(
                    fx.storage.dataset_store().unwrap().query_rows(dataset_id, None, &[], None, None, None).is_err(),
                    "{backend:?}: the drop must survive A's rollback"
                ),
                Call::MergeShard => assert_eq!(
                    val(&fx.storage, shard_row).as_deref(),
                    Some("shard"),
                    "{backend:?}: the merged row must survive A's rollback"
                ),
            }
        }
    }
}
