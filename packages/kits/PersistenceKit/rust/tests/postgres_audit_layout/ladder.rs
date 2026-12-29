use crate::common::TestDatabase;
use persistence_kit::{AuditEvent, Storage};
use super::support::*;
use super::support_packed::*;

#[test]
fn packed_layout_audit_table_is_refused_at_open_and_left_unchanged() {
    let Some(db) = TestDatabase::from_env("packed_layout_audit_table_is_refused_at_open_and_left_unchanged") else {
        return;
    };
    let mut admin = raw(&db);
    make_packed_layout(&mut admin,&legacy_event());
    let before = audit_columns(&mut admin);
    let s = storage(&db);
    let refusal = Err(persistence_kit::StorageError::StorageLayoutRequiresMigration {
        stored_version: 0,
        current_version: 1,
    });
    assert_eq!(s.open(&schema()), refusal);
    assert_eq!(s.migrate(&schema()), refusal);
    assert_eq!(audit_columns(&mut admin), before);
    admin.batch_execute(
        r#"CREATE TABLE moot._storagekit_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
           INSERT INTO "moot"."_storagekit_meta" VALUES ('schema_version:persistence-kit-layout', '1')"#,
    ).unwrap();
    for result in [s.open(&schema()), s.migrate(&schema())] {
        match result {
            Err(persistence_kit::StorageError::BackendUnavailable { reason }) => {
                assert!(reason.contains("mootx01 upgrade"));
                assert!(reason.contains("hlc_packed"));
            }
            other => panic!("expected the packed-layout refusal, got {other:?}"),
        }
        assert_eq!(audit_columns(&mut admin), before);
        assert_eq!(s.current_schema_version_for(&schema().kit_id), Ok(0));
    }
    s.close().unwrap();
    assert_eq!(audit_columns(&mut admin), before, "a refused open must not touch the table");

    let Some(old) = TestDatabase::from_env("packed_layout_audit_table_is_refused_at_open_and_left_unchanged") else {
        return;
    };
    let mut old_admin = raw(&old);
    make_packed_layout_with(&mut old_admin, &AuditEvent { reason: None, ..legacy_event() }, false);
    let before = audit_columns(&mut old_admin);
    let s = storage(&old);
    assert_eq!(s.open(&schema()), refusal);
    s.close().unwrap();
    assert_eq!(audit_columns(&mut old_admin), before, "a refused open must not add columns either");
}
