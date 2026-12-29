// codechi:test rit
//! Inbound timestamp seconds: range refusal and millisecond storage through `apply_record`.

use super::*;
use super::support::*;

#[test]
fn timestamp_unit_public_try_from_refuses_out_of_range() {
    use crate::SyncValueBox;

    // A blanket TryFrom via From has Infallible as its error. Keep the
    // error generic so accepting the input fails an assertion rather than
    // preventing this regression test from compiling with that conversion.
    fn assert_refusal<E: std::error::Error + 'static>(result: Result<TypedValue, E>, seconds: i64) {
        let error = result.expect_err("out-of-range timestamp seconds must be refused");
        let error = (&error as &dyn std::error::Error)
            .downcast_ref::<SyncError>()
            .expect("conversion must return the public SyncError");
        assert!(
            matches!(error, SyncError::DecodingFailure { detail } if detail == "timestamp seconds out of range"),
            "expected structured timestamp range refusal for {seconds}, got {error:?}"
        );
    }

    for seconds in [9_007_199_254_740_993, -9_007_199_254_740_993, i64::MAX, i64::MIN] {
        for boxed in [
            SyncValueBox::Timestamp(seconds),
            SyncValueBox::Array(vec![SyncValueBox::Timestamp(seconds)]),
            SyncValueBox::Array(vec![SyncValueBox::Array(vec![SyncValueBox::Timestamp(seconds)])]),
        ] {
            assert_refusal(TypedValue::try_from(boxed), seconds);
        }
    }
}

#[test]
fn timestamp_unit_apply_record_stores_milliseconds() {
    use crate::SyncValueBox;
    for policy in [ConflictPolicy::LastWriterWinsByHLC, ConflictPolicy::FieldLevelLWW] {
        for seconds in [0, 1_700_000_000, -1_700_000_000, 9_007_199_254_740_992, -9_007_199_254_740_992] {
            let (storage, table, mut record) = timestamp_unit_apply_fixture(policy);
            record.values.as_mut().unwrap().entries.insert("at".to_string(), SyncValueBox::Timestamp(seconds));
            apply_record(&record, &table, &storage).expect("valid seconds must apply");
            let rows = storage.row_store().query("items", None, &[], None, None).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].get("at"), Some(&TypedValue::Timestamp(seconds * 1000)));
            assert_eq!(read_fed_sync_hlc(&storage.row_store(), "items", &record.row_key).expect("side-table read"), Some(record.hlc.into()));
            if policy == ConflictPolicy::FieldLevelLWW {
                let columns = read_fed_column_hlcs(&storage.row_store(), "items", &record.row_key).expect("side-table read");
                assert_eq!(columns.entries.get("at"), Some(&record.hlc));
            }
        }
    }
}

#[test]
fn timestamp_unit_apply_record_refuses_before_row_or_metadata_write() {
    use crate::SyncValueBox;
    for policy in [ConflictPolicy::LastWriterWinsByHLC, ConflictPolicy::FieldLevelLWW] {
        for seconds in [9_007_199_254_740_993, -9_007_199_254_740_993, i64::MAX, i64::MIN] {
            for seed_existing in [false, true] {
                for nested in [false, true] {
                    let (storage, table, mut record) = timestamp_unit_apply_fixture(policy);
                    if seed_existing {
                        apply_record(&record, &table, &storage).expect("seed valid row");
                    }
                    let row_store = storage.row_store();
                    let before_rows = row_store.query("items", None, &[], None, None).unwrap();
                    let before_hlc = read_fed_sync_hlc(&row_store, "items", &record.row_key).expect("side-table read");
                    let before_columns = read_fed_column_hlcs(&row_store, "items", &record.row_key).expect("side-table read");
                    let invalid = SyncValueBox::Timestamp(seconds);
                    let invalid = if nested { SyncValueBox::Array(vec![SyncValueBox::Array(vec![invalid])]) } else { invalid };
                    record.values.as_mut().unwrap().entries.insert("at".to_string(), invalid);
                    record.hlc.physical_time += 1;
                    record.column_hlcs.as_mut().unwrap().entries.insert("at".to_string(), record.hlc);
                    assert!(matches!(apply_record(&record, &table, &storage), Err(ApplyFailure::Failed)),
                        "apply_record must refuse {seconds}, policy={policy:?}, existing={seed_existing}, nested={nested}");
                    let after_rows = row_store.query("items", None, &[], None, None).unwrap();
                    assert_eq!(after_rows.len(), before_rows.len(), "refusal must not insert a row");
                    if seed_existing {
                        assert_eq!(after_rows[0].get("at"), before_rows[0].get("at"), "refusal must not change the row");
                    }
                    assert_eq!(read_fed_sync_hlc(&row_store, "items", &record.row_key).expect("side-table read"), before_hlc);
                    assert_eq!(read_fed_column_hlcs(&row_store, "items", &record.row_key).expect("side-table read"), before_columns);
                }
            }
        }
    }
}
