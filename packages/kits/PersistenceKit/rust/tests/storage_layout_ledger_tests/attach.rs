use super::support::*;
use crate::common::sqlite_at::sqlite_at;
use crate::common::ScratchDir;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::{Storage, StorageError};

#[test]
fn attach_old_layout_without_writing() {
    for audit in [SHORT_NAME_AUDIT, LONG_NAME_AUDIT] {
        for (layout, expected) in [
            (None, vec![]),
            (Some(0), vec![("persistence-kit-layout".to_string(), "0".to_string())]),
        ] {
            let dir = ScratchDir::new("sll_attach");
            let path = dir.file("estate.sqlite");
            sqlite_old_layout(&path, audit, layout);
            persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
                .unwrap().unwrap().execute_batch(
                    "CREATE TABLE legacy (id TEXT NOT NULL PRIMARY KEY);
                     INSERT INTO legacy VALUES ('00000000-0000-0000-0000-00000000002a');",
                ).unwrap();
            let storage = sqlite_at(&path);
            let before = file_bytes(&path);
            assert_attach_reads_legacy_row(&storage);
            assert_eq!(file_bytes(&path), before);
            assert_eq!(sqlite_query(&path, "SELECT kit_id, CAST(version AS TEXT) FROM _storagekit_migrations \
                WHERE kit_id = 'persistence-kit-layout'"), expected);
        }
    }
}

#[test]
fn attach_refuses_frozen_schema_without_writing() {
    for layout in [None, Some(0)] {
        let dir = ScratchDir::new("sll_attach_frozen");
        let path = dir.file("estate.sqlite");
        sqlite_old_layout(&path, SHORT_NAME_AUDIT, layout);
        let storage = sqlite_at(&path);
        let before = file_bytes(&path);
        let schema = SchemaDeclaration::new("k", 2, vec![]);
        assert_eq!(storage.open_existing_for_upgrade(&schema), Err(StorageError::FrozenSchemaRequiresMigration {
            kit_id: "k".into(),
            stored_version: 1,
            declared_version: 2,
        }), "layout={layout:?}");
        assert_eq!(file_bytes(&path), before);
    }
}

#[test]
fn attach_missing_ledger_refuses_version_one_without_writing() {
    let dir = ScratchDir::new("sll_attach_no_ledger");
    let path = dir.file("estate.sqlite");
    let storage = sqlite_at(&path);
    let raw = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
        .unwrap().unwrap();
    raw.execute_batch(SHORT_NAME_AUDIT).unwrap();
    let before = file_bytes(&path);
    assert_eq!(storage.open_existing_for_upgrade(&kit()), Err(StorageError::FrozenSchemaRequiresMigration {
        kit_id: "k".into(),
        stored_version: 0,
        declared_version: 1,
    }));
    assert_eq!(file_bytes(&path), before);
}
