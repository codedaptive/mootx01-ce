use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};
use crate::sqlite_long_name_audit_support::{legacy_file, ESTATE};
use crate::support::ScratchDir;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;

#[test]
fn failed_conversion_rolls_back_column_renames_and_preserves_rows() {
    let scratch = ScratchDir::new("audit_rollback");
    let path = scratch.file();
    legacy_file(&path, 1);
    let db = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    db.execute_batch("ALTER TABLE _storagekit_audit ADD COLUMN after_adj INTEGER; UPDATE _storagekit_audit SET after_adj=99;").unwrap();
    drop(db);
    let storage = SqliteStorage::new(EstateConfiguration::new(Uuid::parse_str(ESTATE).unwrap(),
        BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 })).unwrap();
    let err = upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).expect_err("conflicting column must refuse upgrade");
    assert!(format!("{err:?}").contains("duplicate column name"), "{err:?}");
    storage.close().unwrap();
    let db = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    let mut info = db.prepare("PRAGMA table_info(_storagekit_audit)").unwrap();
    let columns: Vec<String> = info.query_map([], |row| row.get(1)).unwrap().collect::<Result<_, _>>().unwrap();
    for name in ["before_adjective", "before_operational", "before_provenance"] { assert!(columns.iter().any(|c| c == name), "missing {name}"); }
    for name in ["before_adj", "before_op", "before_pv"] { assert!(!columns.iter().any(|c| c == name), "unexpected {name}"); }
    let count: i64 = db.query_row("SELECT count(*) FROM _storagekit_audit", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 2);
    let preserved: i64 = db.query_row(r#"SELECT count(*) FROM _storagekit_audit WHERE
      estate_uuid='00000000-0000-0000-0000-000000000001' AND row_id='00000000-0000-0000-0000-000000000002'
      AND after_adj=99 AND ((event_id='00000000-0000-0000-0000-000000000011' AND hlc=((1<<56)|(1<<40)|100)
      AND physical_time=100 AND logical_count=1 AND node_id=1 AND verb='create' AND actor='alice'
      AND before_adjective IS NULL AND before_operational IS NULL AND before_provenance IS NULL
      AND after_adjective=11 AND after_operational=12 AND after_provenance=13 AND before_lattice_anchor IS NULL AND after_lattice_anchor=14)
      OR (event_id='00000000-0000-0000-0000-000000000012' AND hlc=((2<<56)|(2<<40)|200)
      AND physical_time=200 AND logical_count=2 AND node_id=2 AND verb='update' AND actor='bob'
      AND before_adjective=21 AND before_operational=22 AND before_provenance=23
      AND after_adjective=24 AND after_operational=25 AND after_provenance=26 AND before_lattice_anchor=27 AND after_lattice_anchor=28))"#, [], |r| r.get(0)).unwrap();
    assert_eq!(preserved, 2);
}
