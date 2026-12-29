use crate::common::ScratchDir;
use persistence_kit::{BackendConfiguration, ColumnDeclaration, EstateConfiguration, SchemaDeclaration, SqliteStorage, Storage, TableDeclaration};
use uuid::Uuid;

#[test]
fn activate_inside_read_snapshot_is_the_no_op() {
    let dir = ScratchDir::new("snapshot-activate");
    let schema = SchemaDeclaration::new("SnapshotKit", 1, vec![TableDeclaration::new(
        "items", vec![ColumnDeclaration::text("id")], vec!["id".into()],
    )]);
    let config = |name: &str| EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: dir.file(name), busy_timeout_secs: 5.0,
    });
    let ordinary = SqliteStorage::new(config("ordinary.sqlite")).unwrap();
    ordinary.open(&schema).unwrap();
    let activated_config = config("activated.sqlite");
    let seed = SqliteStorage::new(activated_config.clone()).unwrap();
    seed.open(&schema).unwrap();
    seed.close().unwrap();
    drop(seed);
    let activated = SqliteStorage::admit(activated_config).unwrap().unwrap();
    activated.activate().unwrap();
    for (case, storage) in [("ordinary", &ordinary), ("activated", &activated)] {
        let mut inside = None;
        storage.read_snapshot(&mut |_| {
            inside = Some(storage.activate());
            Ok(())
        }).unwrap();
        assert_eq!(inside, Some(Ok(())), "{case}");
    }
}
