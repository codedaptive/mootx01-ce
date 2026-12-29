// codechi:test rit
//! Unit tests: HLC values round-trip through an `.hlc` column.

use super::*;
use crate::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, SchemaDeclaration,
    Storage, StoragePredicate, TableDeclaration, TypedValue,
};
use substrate_types::hlc::HLC;
use uuid::Uuid;

fn make_sqlite_storage() -> crate::test_scratch::Scratched<SqliteStorage> {
    let scratch = crate::test_scratch::ScratchDir::new("hlc_rt");
    let path = scratch.path().join("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite");
    let schema = SchemaDeclaration::new(
        "hlc-test",
        1,
        vec![TableDeclaration::new(
            "events",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::hlc("stamp"), // .hlc so read_value returns TypedValue::Hlc
            ],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open schema");
    crate::test_scratch::Scratched::new(storage, scratch)
}

/// Insert `values` and return the first matching row. Uses
/// `Storage::row_store` explicitly to disambiguate from
/// `StorageTransaction::row_store` (both are implemented by
/// `SqliteStorage`, so a plain `.row_store()` call is ambiguous).
fn insert_and_query(
    storage: &SqliteStorage,
    values: std::collections::BTreeMap<String, TypedValue>,
    row_id: Uuid,
) -> Vec<StorageRow> {
    let rs = Storage::row_store(storage);
    rs.insert("events", values).expect("insert");
    let pred = StoragePredicate::Eq(
        crate::Column::new("events", "id"),
        TypedValue::Uuid(row_id),
    );
    rs.query("events", Some(&pred), &[], None, None)
        .expect("query")
}

#[test]
fn concurrent_transactions_on_one_instance_serialize() {
    // Two in-process threads driving `transaction` on ONE SqliteStorage instance
    // — the corpus ingest queue's background drain loop vs the foreground
    // await_ingest_drain pump — must not collide with "cannot start a
    // transaction within a transaction" (same-connection BEGIN nesting;
    // SQLITE_BUSY arbitration only applies across connections). The tx_coord
    // bracket owner queues the brackets. The test runs 2 threads × 50 transactions.
    let storage = std::sync::Arc::new(make_sqlite_storage());
    let mut handles = Vec::new();
    for t in 0..2i64 {
        let storage = std::sync::Arc::clone(&storage);
        handles.push(std::thread::spawn(move || {
            for i in 0..50i64 {
                let row_id = Uuid::new_v4();
                storage
                    .transaction(IsolationLevel::Serializable, &mut |tx| {
                        let mut values = std::collections::BTreeMap::new();
                        values.insert("id".to_string(), TypedValue::Uuid(row_id));
                        values.insert(
                            "stamp".to_string(),
                            TypedValue::Hlc(HLC::new(t * 1000 + i, 0, 1)),
                        );
                        tx.row_store().insert("events", values)?;
                        Ok(())
                    })
                    .expect("concurrent transaction must serialize, not nest");
            }
        }));
    }
    for h in handles {
        h.join().expect("worker thread panicked");
    }
    // All 100 rows landed (both writers made progress; nothing rolled back).
    let rs = Storage::row_store(&**storage);
    let rows = rs.query("events", None, &[], None, None).expect("query");
    assert_eq!(rows.len(), 100, "every transactional insert must commit");
}

#[test]
fn open_creates_missing_parent_directory() {
    // SQLite creates the file but not its parent dirs, so `SqliteStorage::new`
    // must create a missing parent. Covers a fresh Windows install where the
    // moot-mgr stats store folder does not exist yet.
    let scratch = crate::test_scratch::ScratchDir::new("pk_mkparent");
    let nested = scratch.path().join("a").join("b");
    assert!(!nested.exists(), "precondition: nested dir must not exist yet");
    let path = nested.join("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("new must create parent dir and open");
    let schema = SchemaDeclaration::new(
        "mkparent-test",
        1,
        vec![TableDeclaration::new(
            "t",
            vec![ColumnDeclaration::text("id")],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("schema open");
    assert!(path.exists(), "database file should exist after open");
}

#[test]
fn hlc_round_trip_known_answer() {
    // physical_time fits in 40 bits, logical_count in 16 bits, node_id in 8 bits.
    // These values pin the canonical packing against the HLC::from_packed inverse.
    let original = HLC::new(0x0102030405_i64, 0x0607, 0x08);
    let storage = make_sqlite_storage();
    let row_id = Uuid::new_v4();

    let mut values = std::collections::BTreeMap::new();
    values.insert("id".into(), TypedValue::Uuid(row_id));
    values.insert("stamp".into(), TypedValue::Hlc(original));

    let rows = insert_and_query(&storage, values, row_id);
    assert_eq!(rows.len(), 1);

    // TypedValue::Hlc(HLC) — HLC is Copy so pattern gives a copy.
    match rows[0].get("stamp") {
        Some(TypedValue::Hlc(read_back)) => {
            assert_eq!(
                read_back.physical_time, original.physical_time,
                "physical_time mismatch: {} ≠ {}", read_back.physical_time, original.physical_time
            );
            assert_eq!(
                read_back.logical_count, original.logical_count,
                "logical_count mismatch: {} ≠ {}", read_back.logical_count, original.logical_count
            );
            assert_eq!(
                read_back.node_id, original.node_id,
                "node_id mismatch: {} ≠ {}", read_back.node_id, original.node_id
            );
            assert_eq!(read_back, &original, "HLC must be bit-identical after round-trip");
        }
        other => panic!("expected TypedValue::Hlc, got {:?}", other),
    }
}

#[test]
fn hlc_zero_round_trip() {
    let original = HLC::ZERO;
    let storage = make_sqlite_storage();
    let row_id = Uuid::new_v4();

    let mut values = std::collections::BTreeMap::new();
    values.insert("id".into(), TypedValue::Uuid(row_id));
    values.insert("stamp".into(), TypedValue::Hlc(original));
    let rows = insert_and_query(&storage, values, row_id);

    match rows[0].get("stamp") {
        Some(TypedValue::Hlc(read_back)) => {
            assert_eq!(read_back, &original);
        }
        other => panic!("expected TypedValue::Hlc, got {:?}", other),
    }
}

#[test]
fn hlc_max_fields_round_trip() {
    // 40-bit physical_time max, 16-bit logical_count max, 0x7F node_id
    // (avoids sign-extension edge case in i8 cast used by from_packed).
    let original = HLC::new(0xFF_FFFF_FFFF_i64, 0xFFFF, 0x7F);
    let storage = make_sqlite_storage();
    let row_id = Uuid::new_v4();

    let mut values = std::collections::BTreeMap::new();
    values.insert("id".into(), TypedValue::Uuid(row_id));
    values.insert("stamp".into(), TypedValue::Hlc(original));
    let rows = insert_and_query(&storage, values, row_id);

    match rows[0].get("stamp") {
        Some(TypedValue::Hlc(read_back)) => {
            assert_eq!(read_back, &original);
        }
        other => panic!("expected TypedValue::Hlc, got {:?}", other),
    }
}
