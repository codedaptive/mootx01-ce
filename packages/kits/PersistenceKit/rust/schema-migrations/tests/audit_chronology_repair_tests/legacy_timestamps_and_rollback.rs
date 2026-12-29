// codechi:test zit
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, repair_audit_chronology};
use persistence_kit_schema_migrations::AuditChronologyRepairReport;
use rusqlite::types::Value;
use super::legacy_estate_support::pre_push1_estate;
use super::legacy_support::{EPOCH_TEXT, applied_at, create_legacy_ledger, file_bytes, insert_ledger, table_exists};
use super::observer_support::Observer;
use super::row_support::{Stored, at, insert_stored};
use super::support::{CHRONO_DDL, LEGACY_TABLE, REPAIR_NOW_MS, ROW_CHRONO_DDL, TempDb, add_components, raw, storage_at};

#[test]
fn push1_timestamps_reach_fixed_point() {
    for (tag, now_ms, stamp) in [
        ("timestamps_positive", 1_700_000_000_123_i64, "2023-11-14T22:13:20.123Z"),
        ("timestamps_negative", -1_i64, "1969-12-31T23:59:59.999Z"),
    ] {
        let db = TempDb::new(tag);
        let conn = raw(&db.0);
        conn.execute_batch(LEGACY_TABLE).expect("legacy audit table");
        add_components(&conn, false);
        conn.execute_batch(CHRONO_DDL).expect("chrono index");
        conn.execute_batch(ROW_CHRONO_DDL).expect("row chrono index");
        insert_stored(&conn, Stored::of(at(1_000_000_000, 3, 2)));
        create_legacy_ledger(&conn);
        insert_ledger(&conn, "kit_zero", Value::Integer(0));
        insert_ledger(&conn, "kit_epoch_text", Value::Text(EPOCH_TEXT.into()));
        insert_ledger(&conn, "kit_positive", Value::Integer(1_700_000_000_123));
        insert_ledger(&conn, "kit_minus_one", Value::Integer(-1));
        insert_ledger(&conn, "kit_minus_1001", Value::Integer(-1001));
        insert_ledger(&conn, "kit_iso", Value::Text("2026-01-01T00:00:00.000Z".into()));
        drop(conn);

        let storage = storage_at(&db.0);
        let first = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), now_ms).expect("the first repair");
        assert_eq!(
            first,
            AuditChronologyRepairReport { rows_repaired: 0, rebuilt_indexes: Vec::new() },
            "the timestamp step is not a row or index repair ({tag})"
        );
        let ledger = applied_at(&raw(&db.0));
        let value = |kit: &str| -> Value {
            ledger.iter().find(|(k, _)| k == kit).map(|(_, v)| v.clone()).expect("a ledger row")
        };
        assert_eq!(
            value("kit_zero"),
            Value::Text(stamp.into()),
            "the INTEGER 0 sentinel takes the supplied instant exactly ({tag})"
        );
        assert_eq!(
            value("kit_epoch_text"),
            Value::Text(stamp.into()),
            "the epoch TEXT takes the same supplied instant exactly ({tag})"
        );
        assert_eq!(
            value("kit_positive"),
            Value::Text("2023-11-14T22:13:20.123Z".into()),
            "a positive epoch-millisecond value normalizes exactly"
        );
        assert_eq!(
            value("kit_minus_one"),
            Value::Text("1969-12-31T23:59:59.999Z".into()),
            "-1 ms normalizes exactly"
        );
        assert_eq!(
            value("kit_minus_1001"),
            Value::Text("1969-12-31T23:59:58.999Z".into()),
            "-1001 ms normalizes exactly"
        );
        assert_eq!(value("kit_iso"), Value::Text("2026-01-01T00:00:00.000Z".into()), "a non-sentinel TEXT is untouched");

        let observer = Observer::open(&db.0);
        let (data, schema) = (observer.data_version(), observer.schema_version());
        let changes = storage.repair_connection_total_changes();
        let files = file_bytes(&db.0);
        assert_eq!(
            repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), 1_700_000_001_124).expect("the second repair"),
            AuditChronologyRepairReport { rows_repaired: 0, rebuilt_indexes: Vec::new() }
        );
        assert_eq!(storage.repair_connection_total_changes(), changes, "the second repair updates no ledger row ({tag})");
        assert_eq!(
            (observer.data_version(), observer.schema_version()),
            (data, schema),
            "the second repair commits nothing ({tag})"
        );
        assert_eq!(file_bytes(&db.0), files, "the second repair writes no file byte ({tag})");
        assert_eq!(applied_at(&raw(&db.0)), ledger, "the second repair leaves every timestamp as it was ({tag})");
    }
}

#[test]
fn push1_absent_ledger_stays_absent() {
    let db = TempDb::new("absent_ledger");
    pre_push1_estate(&db.0, false);
    let storage = storage_at(&db.0);
    assert_eq!(
        repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("the first repair").rows_repaired,
        1,
        "the packed-only row is recovered"
    );
    assert!(!table_exists(&raw(&db.0), "_storagekit_migrations"), "the repair creates no ledger");
    repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("the second repair");
    assert!(!table_exists(&raw(&db.0), "_storagekit_migrations"), "a repeated repair creates no ledger");
}
