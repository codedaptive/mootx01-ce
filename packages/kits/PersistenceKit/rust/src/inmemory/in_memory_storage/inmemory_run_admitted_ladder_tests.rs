// codechi:test zut
use super::{inmemory_run_admitted_ladder, InMemoryStorage};
use crate::error::StorageError;
use crate::schema::{ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration};
use crate::storage::Storage;
use uuid::Uuid;

const KIT: &str = "LadderKit";

fn table(name: &str) -> TableDeclaration {
    TableDeclaration::new(name, vec![ColumnDeclaration::text("id")], vec!["id".to_string()])
}

fn dropping_target(tables: Vec<TableDeclaration>) -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, 3, tables).with_migrations(vec![Migration {
        from_version: 0,
        to_version: 3,
        operations: vec![SchemaOperation::DropTable { name: "ladder_items".to_string() }],
    }])
}

#[test]
fn inmemory_run_admitted_ladder_creates_new_stores_and_kits_and_no_table_at_the_declared_version() {
    let frozen = StorageError::FrozenSchemaRequiresMigration {
        kit_id: KIT.to_string(),
        stored_version: 0,
        declared_version: 3,
    };
    let cases = [
        ("new store", vec![], dropping_target(vec![table("ladder_items")]), Ok(()), 3),
        (
            "new kit on an existing store",
            vec![SchemaDeclaration::new("Base", 1, vec![table("base_items")])],
            dropping_target(vec![table("ladder_items")]),
            Ok(()),
            3,
        ),
        (
            "row-less kit with a declared table present",
            vec![SchemaDeclaration::new("Base", 1, vec![table("ladder_items")])],
            dropping_target(vec![table("ladder_items"), table("ladder_extra")]),
            Err(frozen),
            0,
        ),
        (
            "declared version with a declared table missing",
            vec![SchemaDeclaration::new(KIT, 1, vec![table("ladder_items")])],
            SchemaDeclaration::new(KIT, 1, vec![table("ladder_items"), table("ladder_extra")]),
            Ok(()),
            1,
        ),
    ];
    for (case, opened, target, result, version) in cases {
        let storage = InMemoryStorage::with_estate(Uuid::new_v4());
        for schema in &opened {
            storage.open(schema).expect("setup open");
        }
        assert_eq!(inmemory_run_admitted_ladder(&storage, &target), result, "{case}");
        assert_eq!(storage.table_exists("ladder_items"), Ok(true), "{case}");
        assert_eq!(storage.table_exists("ladder_extra"), Ok(false), "{case}");
        assert_eq!(storage.current_schema_version_for(KIT), Ok(version), "{case}");
    }
}
