use crate::support::*;
use persistence_kit_schema_migrations::{
    mint_schema_upgrade_admission, repair_audit_chronology, upgrade_storage_layout,
    AuditChronologyRepairReport,
};

#[test]
fn repair_runs_once_per_estate() {
    let dir = ScratchDir::new("repair_once");
    let path = dir.file();
    sqlite_old_layout(&path);
    let storage = sqlite_at(&path);
    let admission = mint_schema_upgrade_admission();
    let first = repair_audit_chronology(&storage, Some(&admission), 1_700_000_000_123).unwrap();
    assert_eq!(first.rows_repaired, 1);
    upgrade_storage_layout(&storage, Some(&admission)).unwrap();
    let observer = sqlite_raw(&path);
    assert_eq!(observer.execute(r#"UPDATE "_storagekit_audit"
        SET physical_time = 0, logical_count = 0, node_id = 0 WHERE event_id = 'event'"#, []).unwrap(), 1);
    let before: (i64, i64, i64, i64) = observer.query_row(
        "SELECT hlc, physical_time, logical_count, node_id FROM _storagekit_audit WHERE event_id = 'event'",
        [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    ).unwrap();
    assert_eq!(before, (16_777_216_000_000_001, 0, 0, 0));
    assert_eq!(repair_audit_chronology(&storage, Some(&admission), 1_700_000_000_123).unwrap(),
        AuditChronologyRepairReport { rows_repaired: 0, rebuilt_indexes: vec![] });
    let after: (i64, i64, i64, i64) = observer.query_row(
        "SELECT hlc, physical_time, logical_count, node_id FROM _storagekit_audit WHERE event_id = 'event'",
        [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    ).unwrap();
    assert_eq!(after, before);
}
