// codechi:test zit
use crate::common::TestDatabase;
use crate::support::{pg_at, sqlite_at, ScratchDir};
use persistence_kit::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, Storage, StorageError, TableDeclaration,
};
use persistence_kit_schema_migrations::{migrate_schema, mint_schema_upgrade_admission, SchemaMigrationError};

const KIT: &str = "CreatesKit";

type Case = (&'static str, Vec<SchemaDeclaration>, SchemaDeclaration, Result<(), StorageError>, i32);

fn table(name: &str) -> TableDeclaration {
    TableDeclaration::new(name, vec![ColumnDeclaration::text("id")], vec!["id".to_string()])
}

fn dropping_target(tables: Vec<TableDeclaration>) -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, 3, tables).with_migrations(vec![Migration {
        from_version: 0,
        to_version: 3,
        operations: vec![SchemaOperation::DropTable { name: "creates_items".to_string() }],
    }])
}

fn cases() -> Vec<Case> {
    let frozen = StorageError::FrozenSchemaRequiresMigration {
        kit_id: KIT.to_string(),
        stored_version: 0,
        declared_version: 3,
    };
    vec![
        ("new store", vec![], dropping_target(vec![table("creates_items")]), Ok(()), 3),
        (
            "new kit on an existing store",
            vec![SchemaDeclaration::new("Base", 1, vec![table("base_items")])],
            dropping_target(vec![table("creates_items")]),
            Ok(()),
            3,
        ),
        (
            "row-less kit with a declared table present",
            vec![SchemaDeclaration::new("Base", 1, vec![table("creates_items")])],
            dropping_target(vec![table("creates_items"), table("creates_extra")]),
            Err(frozen),
            0,
        ),
        (
            "declared version with a declared table missing",
            vec![SchemaDeclaration::new(KIT, 1, vec![table("creates_items")])],
            SchemaDeclaration::new(KIT, 1, vec![table("creates_items"), table("creates_extra")]),
            Ok(()),
            1,
        ),
    ]
}

fn assert_case(storage: &dyn Storage, (case, opened, target, result, version): Case) {
    for schema in &opened {
        storage.open(schema).expect("setup open");
    }
    assert_eq!(
        migrate_schema(storage, &target, Some(&mint_schema_upgrade_admission())),
        result.map_err(SchemaMigrationError::Storage),
        "{case}"
    );
    assert_eq!(storage.table_exists("creates_items"), Ok(true), "{case}");
    assert_eq!(storage.table_exists("creates_extra"), Ok(false), "{case}");
    assert_eq!(storage.current_schema_version_for(KIT), Ok(version), "{case}");
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1), "{case}");
}

#[test]
fn migrate_schema_creates_new_stores_and_kits_and_no_table_at_the_declared_version_sqlite() {
    for case in cases() {
        let dir = ScratchDir::new("migrate_schema_creates");
        let path = dir.file();
        std::fs::File::create(&path).expect("an empty SQLite file");
        assert_case(&sqlite_at(&path), case);
    }
}

#[test]
fn migrate_schema_creates_new_stores_and_kits_and_no_table_at_the_declared_version_postgres() {
    for case in cases() {
        let Some(db) = TestDatabase::from_env("migrate_schema_creates_pg") else { return };
        assert_case(&pg_at(db.url()), case);
    }
}
