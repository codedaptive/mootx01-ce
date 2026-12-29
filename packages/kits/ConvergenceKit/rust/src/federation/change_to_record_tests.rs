// codechi:test rit
//! Tests of `change_to_record`'s HLC stamping: an exhausted generator withholds the record, a supplied stamp bypasses it.

use super::*;

#[test]
fn change_to_record_hlc_refusal_withholds_and_reports_without_row_values() {
    const TABLE: &str = "change_to_record_hlc_refusal_private_items";
    const SECRET: &str = "hlc-refusal-secret-row-value";
    let generator = Arc::new(Mutex::new(HLCGenerator::with_state(3, i64::MAX, i32::MAX)));
    let change = TableChange {
        table: TABLE.to_string(),
        event: StorageEvent::Insert,
        row_key: Some(Uuid::nil()),
        values: Some(BTreeMap::from([(
            "note".to_string(), TypedValue::Text(SECRET.to_string()),
        )])),
        hlc: None,
        origin: ChangeOrigin::Local,
        changed_columns: None,
    };

    assert!(change_to_record(change, 1, "test-kit", &generator, ConflictPolicy::LastWriterWinsByHLC).is_none());
    assert_eq!(generator.lock().unwrap().current_time(), HLC {
        physical_time: i64::MAX, logical_count: i32::MAX, node_id: 3,
    });
    let lines: Vec<String> = OBSERVER_LOG_LINES.lock().unwrap().iter()
        .filter(|line| line.contains(TABLE)).cloned().collect();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("withheld, not retracted"));
    assert!(lines[0].contains("HLC"));
    assert!(!lines[0].contains(SECRET));
}

#[test]
fn change_to_record_hlc_supplied_stamp_bypasses_exhausted_generator() {
    let generator = Arc::new(Mutex::new(HLCGenerator::with_state(3, i64::MAX, i32::MAX)));
    let change = TableChange {
        table: "change_to_record_hlc_supplied_items".to_string(),
        event: StorageEvent::Insert,
        row_key: Some(Uuid::nil()),
        values: None,
        hlc: Some(HLC { physical_time: 1234, logical_count: 7, node_id: 9 }),
        origin: ChangeOrigin::Local,
        changed_columns: None,
    };

    let record = change_to_record(change, 1, "test-kit", &generator, ConflictPolicy::LastWriterWinsByHLC)
        .expect("a supplied HLC must not require minting");
    assert_eq!(record.hlc, PackedHLC { physical_time: 1234, logical_count: 7, node_id: 9 });
    assert_eq!(generator.lock().unwrap().current_time(), HLC {
        physical_time: i64::MAX, logical_count: i32::MAX, node_id: 3,
    });
}
