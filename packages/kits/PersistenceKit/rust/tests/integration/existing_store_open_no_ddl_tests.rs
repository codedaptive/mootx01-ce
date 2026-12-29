use super::pg_layout_snapshot::pg_snapshot;
use super::storage_layout_ledger_support::{kit, pg_at, pg_client};
use crate::common::{sqlite_at::sqlite_at, ScratchDir, TestDatabase};
use persistence_kit::Storage;
use rusqlite::OpenFlags;

fn check_existing_store<S, T>(
    storage: impl Fn() -> S,
    snapshot: impl Fn() -> T,
    remove_objects: impl Fn(),
    assert_absent: impl Fn(),
) where
    S: Storage,
    T: Eq + std::fmt::Debug,
{
    storage().open(&kit()).unwrap();
    let before = snapshot();
    storage().open(&kit()).unwrap();
    assert_eq!(snapshot(), before);
    storage().migrate(&kit()).unwrap();
    assert_eq!(snapshot(), before);

    remove_objects();
    assert_absent();
    let before = snapshot();
    storage().open(&kit()).unwrap();
    assert_eq!(snapshot(), before);
    assert_absent();
    storage().migrate(&kit()).unwrap();
    assert_eq!(snapshot(), before);
    assert_absent();
}

#[test]
fn sqlite_existing_store_open_and_migrate_leave_layout_unchanged() {
    let dir = ScratchDir::new("sqlite_existing_no_layout_ddl");
    let path = dir.file("estate.sqlite");
    let snapshot = || {
        let raw = persistence_kit::sqlite_open_v2(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap().unwrap();
        let mut stmt = raw.prepare(
            "SELECT type, name, tbl_name, sql FROM sqlite_master ORDER BY type, name",
        ).unwrap();
        stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?,
                row.get::<_, String>(2)?, row.get::<_, Option<String>>(3)?))
        }).unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap()
    };
    check_existing_store(
        || sqlite_at(&path),
        snapshot,
        || {
            let raw = persistence_kit::sqlite_open_v2(&path, OpenFlags::SQLITE_OPEN_READ_WRITE)
                .unwrap().unwrap();
            raw.execute_batch("DROP TABLE _storagekit_blobs; DROP INDEX _storagekit_audit_chrono")
                .unwrap();
        },
        || {
            let catalog = snapshot();
            for name in ["_storagekit_blobs", "_storagekit_audit_chrono"] {
                assert!(!catalog.iter().any(|row| row.1 == name), "{name} exists");
            }
        },
    );
}

#[test]
fn postgres_existing_store_open_and_migrate_leave_layout_unchanged() {
    let Some(db) = TestDatabase::from_env("pg_existing_no_layout_ddl") else { return };
    let url = db.url();
    check_existing_store(
        || pg_at(url),
        || pg_snapshot(url),
        || {
            pg_client(url).batch_execute(
                r#"DROP TABLE "moot"."_storagekit_blobs"; DROP INDEX "moot"."_storagekit_audit_chrono""#,
            ).unwrap();
        },
        || {
            let mut client = pg_client(url);
            for name in ["moot._storagekit_blobs", "moot._storagekit_audit_chrono"] {
                let absent: bool = client.query_one("SELECT to_regclass($1) IS NULL", &[&name])
                    .unwrap().get(0);
                assert!(absent, "{name} exists");
            }
        },
    );
}
