use crate::common::ScratchDir;
use persistence_kit::{BackendConfiguration, ColumnDeclaration, EstateCacheConfig, EstateConfiguration, SchemaDeclaration, SqliteStorage, Storage, TableDeclaration, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

#[test]
fn read_snapshot_isolation() {
    let dir = ScratchDir::new("snapshot-isolation");
    let mut config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: dir.file("estate.sqlite"), busy_timeout_secs: 5.0,
    });
    config.cache_config = EstateCacheConfig::disabled();
    let schema = SchemaDeclaration::new("SnapshotKit", 1, vec![TableDeclaration::new(
        "items", vec![ColumnDeclaration::text("id")], vec!["id".into()],
    )]);
    let a = SqliteStorage::new(config.clone()).unwrap();
    a.open(&schema).unwrap();
    a.row_store().insert("items", BTreeMap::from([("id".into(), TypedValue::Text("first".into()))])).unwrap();
    let b = SqliteStorage::new(config).unwrap();
    b.open_existing(&schema).unwrap();
    a.read_snapshot(&mut |tx| {
        assert_eq!(tx.row_store().count("items", None)?, 1);
        b.row_store().insert("items", BTreeMap::from([("id".into(), TypedValue::Text("second".into()))]))?;
        assert_eq!(tx.row_store().count("items", None)?, 1);
        Ok(())
    }).unwrap();
    assert_eq!(a.row_store().count("items", None).unwrap(), 2);
}

