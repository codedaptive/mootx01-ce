// codechi:test zit

use persistence_kit::*;
use uuid::Uuid;
use std::collections::BTreeMap;
use persistence_kit::schema::{ColumnDeclaration, Migration, SchemaOperation};
use crate::common::ScratchDir;

#[test]
fn sqlite_later_hop_failure_on_reopened_estate_keeps_committed_layout() {
    let dir = ScratchDir::new("pk_reopened_registry");
    let mut config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: dir.file("estate.sqlite"), busy_timeout_secs: 5.0,
    });
    config.cache_config = persistence_kit::cache_config::EstateCacheConfig::disabled();
    let base = TableDeclaration::new("records", vec![ColumnDeclaration::uuid("id"),
        ColumnDeclaration::text("name")], vec!["id".into()]);
    let base_schema = SchemaDeclaration::new("MigrateOwner", 1, vec![base.clone()])
        .with_migrations(vec![Migration { from_version: 0, to_version: 1, operations: vec![] }]);
    {
        let first = SqliteStorage::new(config.clone()).unwrap();
        first.open(&base_schema).unwrap();
        Storage::row_store(&first).insert("records", BTreeMap::from([
            ("id".into(), TypedValue::Uuid(Uuid::new_v4())),
            ("name".into(), TypedValue::Text("seed".into())),
        ])).unwrap();
        first.close().unwrap();
    }
    let ref_id = ColumnDeclaration::uuid("ref_id").nullable();
    let score = ColumnDeclaration::int("score").with_default(TypedValue::Int(0));
    let tag = ColumnDeclaration::uuid("tag");
    let mut target = base;
    target.columns.extend([ref_id.clone(), score.clone(), tag.clone()]);
    let schema = SchemaDeclaration::new("MigrateOwner", 3, vec![target]).with_migrations(vec![
        Migration { from_version: 0, to_version: 1, operations: vec![] },
        Migration { from_version: 1, to_version: 2, operations: vec![
            SchemaOperation::AddColumn { table: "records".into(), column: ref_id }] },
        Migration { from_version: 2, to_version: 3, operations: vec![
            SchemaOperation::AddColumn { table: "records".into(), column: score },
            SchemaOperation::AddColumn { table: "records".into(), column: tag }] },
    ]);
    let reopened = SqliteStorage::new(config).unwrap();
    assert!(matches!(crate::admitted::sqlite(&reopened, &schema), Err(StorageError::MigrationFailed { version: 3, .. })));
    assert_eq!(reopened.current_schema_version_for("MigrateOwner").unwrap(), 2);
    let columns: Vec<String> = reopened.registered_schema_for_test().0.unwrap()
        .tables.iter().find(|t| t.name == "records").unwrap().columns.iter()
        .map(|c| c.name.clone()).collect();
    assert_eq!(columns, ["id", "name", "ref_id"],
        "reopened records must register only committed columns");
}
