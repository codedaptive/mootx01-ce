use crate::support::{pg_at, pg_client, pg_old_layout};
use persistence_kit::pg_test_support::TestDatabase;
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};

#[test]
fn layout_stamp_failure_rolls_back_archive() {
    let Some(db) = TestDatabase::from_env("layout_archive_rollback") else { return };
    pg_old_layout(db.url());
    let mut client = pg_client(db.url());
    let schema = "pk_0123456789abcdef0123456789abcdef";
    client.batch_execute(&format!(r#"
        CREATE SCHEMA {schema};
        CREATE TABLE {schema}.items (id int);
        ALTER TABLE moot._storagekit_meta ADD CONSTRAINT refuse_layout_stamp
            CHECK ("key" <> 'schema_version:persistence-kit-layout');
    "#)).unwrap();
    let storage = pg_at(db.url());
    let admission = mint_schema_upgrade_admission();
    let error = upgrade_storage_layout(&storage, Some(&admission)).unwrap_err();
    assert!(error.to_string().contains("23514"), "{error}");
    let row = client.query_one(&format!("SELECT to_regclass('{schema}.items') IS NOT NULL,
        NOT EXISTS (SELECT FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                    WHERE n.nspname = 'moot_archive')"), &[]).unwrap();
    assert!(row.get::<_, bool>(0));
    assert!(row.get::<_, bool>(1));
    client.batch_execute("ALTER TABLE moot._storagekit_meta DROP CONSTRAINT refuse_layout_stamp").unwrap();
    let report = upgrade_storage_layout(&storage, Some(&admission)).unwrap();
    let moved: Vec<_> = report.archived_relations.iter()
        .map(|relation| (relation.source_schema.as_str(), relation.source_name.as_str())).collect();
    assert_eq!(moved, vec![(schema, "items")]);
}
