// codechi:test zit

use crate::common::sqlite_at::sqlite_at;
use crate::common::ScratchDir;
use persistence_kit::Storage;
use super::support::*;

const OLD_LAYOUTS: [(&str, &str, Option<i64>); 3] = [
    ("no layout row", SHORT_NAME_AUDIT, None),
    ("layout row at 0", SHORT_NAME_AUDIT, Some(0)),
    ("long-name audit, no layout row", LONG_NAME_AUDIT, None),
];

#[test]
fn sqlite_old_layout_is_refused_by_open_existing_and_unchanged() {
    for (case, audit, layout_row) in OLD_LAYOUTS {
        let dir = ScratchDir::new("sll_refused");
        let path = dir.file("estate.sqlite");
        sqlite_old_layout(&path, audit, layout_row);
        let reader = sqlite_at(&path);
        let before = file_bytes(&path);
        assert_eq!(reader.open_existing(&kit()), Err(layout_refusal_at_zero()), "{case}");
        assert_eq!(file_bytes(&path), before, "{case}: the store is unchanged");
    }
}

#[test]
fn sqlite_migrate_refuses_an_old_layout_and_changes_nothing() {
    for (case, audit, layout_row) in OLD_LAYOUTS {
        let dir = ScratchDir::new("sll_migrate_refused");
        let path = dir.file("estate.sqlite");
        sqlite_old_layout(&path, audit, layout_row);
        let storage = sqlite_at(&path);
        let before = file_bytes(&path);
        assert_eq!(storage.migrate(&kit()), Err(layout_refusal_at_zero()), "{case}");
        assert_eq!(file_bytes(&path), before, "{case}: the store is unchanged");
    }
}

#[test]
fn sqlite_migrate_on_a_new_store_stamps_the_layout() {
    let dir = ScratchDir::new("sll_new");
    let path = dir.file("estate.sqlite");
    let storage = sqlite_at(&path);
    storage.migrate(&kit()).expect("migrate");
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1));
}

#[test]
fn sqlite_migrated_layout_opens_existing_without_a_write() {
    let dir = ScratchDir::new("sll_reopen");
    let path = dir.file("estate.sqlite");
    let writer = sqlite_at(&path);
    writer.migrate(&kit()).expect("migrate");
    writer.close().expect("close the writer");
    drop(writer);
    let reader = sqlite_at(&path);
    let before = file_bytes(&path);
    assert_eq!(reader.open_existing(&kit()), Ok(()));
    assert_eq!(file_bytes(&path), before, "open_existing writes nothing");
}

#[test]
fn open_refuses_an_old_layout_and_writes_nothing() {
    for (case, audit, version) in OLD_LAYOUTS {
        let dir = ScratchDir::new("sll_open_refusal");
        let path = dir.file("estate.sqlite");
        sqlite_old_layout(&path, audit, version);
        let storage = sqlite_at(&path);
        let before = file_bytes(&path);
        let refusal = storage.open(&kit()).unwrap_err();
        assert_eq!(refusal, layout_refusal_at_zero(), "{case}");
        assert_eq!(
            refusal.to_string(),
            "storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade",
            "{case}"
        );
        assert_eq!(file_bytes(&path), before, "{case}");
    }
}

#[test]
fn pre_ledger_store_requires_upgrade() {
    let dir = ScratchDir::new("sll_pre_ledger");
    let path = dir.file("estate.sqlite");
    let storage = sqlite_at(&path);
    let raw = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap().unwrap();
    raw.execute_batch(SHORT_NAME_AUDIT).unwrap();
    let before = sqlite_snapshot(&raw);
    assert_eq!(storage.open(&kit()), Err(layout_refusal_at_zero()));
    assert_eq!(sqlite_snapshot(&raw), before);
}

#[test]
fn not_a_persistence_kit_store_is_refused_and_not_stamped() {
    let dir = ScratchDir::new("sll_foreign");
    let path = dir.file("./user data.sqlite");
    let storage = sqlite_at(&path);
    let raw = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap().unwrap();
    raw.execute_batch("CREATE TABLE unrelated(id INTEGER); INSERT INTO unrelated VALUES(42)").unwrap();
    let before = sqlite_snapshot(&raw);
    let expected = persistence_kit::error::StorageError::NotAPersistenceKitStore { location: path.clone() };
    assert_eq!(expected.to_string(), format!("not a PersistenceKit store: {path} holds tables but no PersistenceKit schema ledger and no _storagekit_audit table; nothing was written"));
    for result in [storage.open(&kit()), storage.migrate(&kit())] {
        assert_eq!(result, Err(expected.clone()));
    }
    assert_eq!(sqlite_snapshot(&raw), before);
}
