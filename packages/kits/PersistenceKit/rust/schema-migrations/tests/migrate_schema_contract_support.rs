use persistence_kit::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, Storage, TableDeclaration, TypedValue,
};
use persistence_kit_schema_migrations::{migrate_schema, mint_schema_upgrade_admission};
use std::collections::BTreeMap;
use uuid::Uuid;

const KIT: &str = "MigrateSchemaContract";
const TABLE: &str = "contract_items";

fn score() -> ColumnDeclaration {
    ColumnDeclaration::int("score").with_default(TypedValue::Int(0))
}

pub(crate) fn schema_v2() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, 2, vec![TableDeclaration::new(
        TABLE,
        vec![ColumnDeclaration::uuid("id"), score()],
        vec!["id".into()],
    )])
    .with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::AddColumn { table: TABLE.into(), column: score() }],
    }])
}

pub(crate) fn open_v1_with_row(storage: &dyn Storage) {
    let schema = SchemaDeclaration::new(KIT, 1, vec![TableDeclaration::new(
        TABLE,
        vec![ColumnDeclaration::uuid("id")],
        vec!["id".into()],
    )]);
    storage.open(&schema).expect("open at version 1");
    let row = BTreeMap::from([("id".to_string(), TypedValue::Uuid(Uuid::new_v4()))]);
    storage.row_store().insert(TABLE, row).expect("insert at version 1");
}

pub(crate) fn version_and_score(storage: &dyn Storage) -> (i32, Option<TypedValue>) {
    let rows = storage.row_store().query(TABLE, None, &[], None, None).expect("query");
    (storage.current_schema_version_for(KIT).expect("version"), rows[0].get("score").cloned())
}

pub(crate) fn assert_hop(storage: &dyn Storage) {
    open_v1_with_row(storage);
    assert_eq!(migrate_schema(storage, &schema_v2(), Some(&mint_schema_upgrade_admission())), Ok(()));
    assert_eq!(version_and_score(storage), (2, Some(TypedValue::Int(0))));
}

pub(crate) fn assert_admitted_refusals(storage: &dyn Storage) {
    use persistence_kit::StorageError;
    use persistence_kit_schema_migrations::SchemaMigrationError;
    open_v1_with_row(storage);
    let read_rows = || storage.row_store().query(TABLE, None, &[], None, None).unwrap()
        .into_iter().map(|row| row.values).collect::<Vec<_>>();
    let rows = read_rows();
    for (kit, version, error) in [
        (KIT, 0, StorageError::SchemaMismatch { expected: 0, actual: 1 }),
        ("other", 2, StorageError::FrozenSchemaRequiresMigration {
            kit_id: "other".into(),
            stored_version: 0,
            declared_version: 2,
        }),
    ] {
        let mut tables = schema_v2().tables;
        let mut extra = tables[0].clone();
        extra.name = "extra".into();
        tables.insert(0, extra);
        let target = SchemaDeclaration::new(kit, version, tables);
        assert_eq!(migrate_schema(storage, &target, Some(&mint_schema_upgrade_admission())),
            Err(SchemaMigrationError::Storage(error)), "{kit}");
        assert_eq!(storage.current_schema_version_for(KIT), Ok(1));
        assert_eq!(storage.current_schema_version_for("other"), Ok(0));
        assert_eq!(storage.table_exists("extra"), Ok(false));
        assert_eq!(read_rows(), rows);
    }
}
