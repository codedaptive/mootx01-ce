use locus_kit::schema;
use locus_kit_schema_migrations::{repair_locus_kit_access_fields, upgrade_locus_kit_schema};
use persistence_kit::types::TypedValue;
use persistence_kit::{sqlite_open_v2, Storage};
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;
use rusqlite::OpenFlags;
use uuid::Uuid;
use crate::scratch::ScratchDir;
use crate::support::{historical_schema, insert_manifest, insert_row, sqlite};

#[test]
fn upgrade_locus_kit_schema_applies_ladder_and_identity_backfill() {
    let admission = mint_schema_upgrade_admission();
    let resolver = |_: &str| Uuid::nil();
    for (version, hops) in [
        (22, vec![23, 24, 25]),
        (23, vec![24, 25]),
        (24, vec![25]),
        (10, vec![19, 20, 21, 22, 23, 24, 25]),
    ] {
        let scratch = ScratchDir::new("migration-ladder");
        let path = scratch.file("estate.sqlite");
        let old = historical_schema(version);
        let storage = sqlite(&path);
        storage.open(&old).unwrap();
        if version == 10 {
            insert_row(&storage, &old, "kg_facts", &[
                ("id", TypedValue::Text("00000000-0000-4000-8000-000000000002".into())),
                ("sourceDrawerID", TypedValue::Text("mootx01".into())),
            ]);
        }
        if version == 23 {
            sqlite_open_v2(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap().unwrap()
                .execute_batch("CREATE INDEX idx_drawers_span_debt ON drawers(id)").unwrap();
        }
        let report = upgrade_locus_kit_schema(&storage, Some(&admission), &resolver, 25).unwrap();
        assert_eq!((report.stored_version, report.reached_version), (version, 25));
        assert_eq!(report.hops_applied, hops, "version={version}");
        assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 25);
        let connection = sqlite_open_v2(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap().unwrap();
        let column_count: i64 = connection.query_row("SELECT count(*) FROM pragma_table_info('snapshot_registry') WHERE name IN ('physical_time','logical_count','node_id')", [], |row| row.get(0)).unwrap();
        assert_eq!(column_count, 3, "version={version}");
        if version == 22 {
            let found: i64 = connection.query_row("SELECT count(*) FROM sqlite_master WHERE type='index' AND name='idx_drawers_eventTime'", [], |row| row.get(0)).unwrap();
            assert_eq!(found, 1);
        }
        if version == 23 {
            let found: i64 = connection.query_row("SELECT count(*) FROM sqlite_master WHERE type='index' AND name='idx_drawers_span_debt'", [], |row| row.get(0)).unwrap();
            assert_eq!(found, 0);
        }
        if version == 10 {
            assert_eq!(report.identity_backfill.unwrap().host_identities, 1);
            let before = storage.row_store().query("kg_facts", None, &[], None, None).unwrap();
            assert_eq!(before.len(), 1);
            assert_eq!(before[0].get("addedBy"), Some(&TypedValue::Text("mootx01".into())));
            let again = upgrade_locus_kit_schema(&storage, Some(&admission), &resolver, 25).unwrap();
            assert!(again.hops_applied.is_empty());
            assert!(again.identity_backfill.is_none());
            let after = storage.row_store().query("kg_facts", None, &[], None, None).unwrap();
            assert_eq!(before[0].values, after[0].values);
        } else {
            assert!(report.identity_backfill.is_none());
        }
    }
}

#[test]
fn repair_locus_kit_access_fields_is_idempotent() {
    let scratch = ScratchDir::new("migration-repair");
    let storage = sqlite(&scratch.file("estate.sqlite"));
    storage.open(&schema::schema()).unwrap();
    insert_manifest(&storage);
    insert_row(&storage, &schema::schema(), "drawers", &[
        ("id", TypedValue::Text("00000000-0000-4000-8000-000000000002".into())),
        ("parent_node_id", TypedValue::Text("00000000-0000-4000-8000-000000000003".into())),
        ("lineageID", TypedValue::Text("00000000-0000-4000-8000-000000000004".into())),
        ("adjectiveBitmap", TypedValue::Bitmap(8 << 6)),
        ("content_fingerprint", TypedValue::Blob(vec![42; 32])),
    ]);
    let admission = mint_schema_upgrade_admission();
    assert_eq!(repair_locus_kit_access_fields(&storage, Some(&admission), 1_700_000_000_000).unwrap().drawers, 1);
    let drawers = storage.row_store().query("drawers", None, &[], None, None).unwrap();
    assert_eq!(drawers[0].get("content_fingerprint"), Some(&TypedValue::Blob(vec![42; 32])));
    assert_eq!(repair_locus_kit_access_fields(&storage, Some(&admission), 1_700_000_000_000).unwrap().drawers, 0);
}
