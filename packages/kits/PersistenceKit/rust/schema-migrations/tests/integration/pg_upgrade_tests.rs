use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};
use persistence_kit::pg_test_support::TestDatabase;
use crate::postgres_audit_layout::support::legacy_event;
use crate::postgres_audit_layout::support_packed::make_packed_layout;
use super::pg_support::*;

#[test]
fn pg_upgrade_storage_layout_brings_an_old_layout_current() {
    let Some(db) = TestDatabase::from_env("pg_storage_layout_migrate") else { return };
    pg_old_layout(db.url());
    upgrade_storage_layout(&pg_at(db.url()), Some(&mint_schema_upgrade_admission())).expect("upgrade layout");
    assert_eq!(
        pg_rows(
            db.url(),
            r#"SELECT "key", "value" FROM "moot"."_storagekit_meta" WHERE "key" = 'schema_version:persistence-kit-layout'"#,
        ),
        vec![("schema_version:persistence-kit-layout".to_string(), "1".to_string())]
    );
    assert_eq!(
        pg_rows(
            db.url(),
            "SELECT column_name::text, data_type::text FROM information_schema.columns \
             WHERE table_schema = 'moot' AND table_name = '_storagekit_audit' \
               AND column_name IN ('reason', 'physical_time', 'logical_count', 'node_id') ORDER BY 1",
        ),
        vec![
            ("logical_count".to_string(), "bigint".to_string()),
            ("node_id".to_string(), "bigint".to_string()),
            ("physical_time".to_string(), "bigint".to_string()),
            ("reason".to_string(), "text".to_string()),
        ]
    );
}

#[test]
fn pg_upgrade_storage_layout_of_a_packed_layout_stamps_the_layout() {
    let Some(db) = TestDatabase::from_env("pg_storage_layout_packed") else { return };
    make_packed_layout(&mut pg_client(db.url()), &legacy_event());
    upgrade_storage_layout(&pg_at(db.url()), Some(&mint_schema_upgrade_admission())).expect("the ladder converts the table");
    assert_eq!(
        pg_rows(
            db.url(),
            r#"SELECT "key", "value" FROM "moot"."_storagekit_meta" WHERE "key" = 'schema_version:persistence-kit-layout'"#,
        ),
        vec![("schema_version:persistence-kit-layout".to_string(), "1".to_string())]
    );
}
