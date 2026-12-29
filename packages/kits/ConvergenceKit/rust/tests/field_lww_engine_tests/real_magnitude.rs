// codechi:test rit
use persistence_kit::TypedValue;
use convergence_kit::SyncEngine;
use uuid::Uuid;

use super::support::{make_flww_record, make_pair, make_storage, read_col};

// ----- full-width column HLC ordering at real magnitude --------------
//
// The tests in column_merge.rs and tombstone.rs use small synthetic
// physicalTime values (100-200ms). The packed 40-bit HLC form truncates
// physical times above 0xFF_FFFF_FFFF, so the two tests below use real wall-clock magnitudes above that ceiling. A
// truncated column HLC would order them wrongly. The OLDER and NEWER values
// are 60 seconds apart.

/// Real-magnitude form of `same_column_newer_inbound_wins`: same shape, with
/// physical times a real `HLCGenerator` produces, above the 40-bit ceiling.
/// The synthetic T=100/T=200 values in column_merge.rs do not reach it.
#[test]
fn same_column_real_magnitude_newer_inbound_wins() {
    const TRUNCATION_CEILING: i64 = 0xFF_FFFF_FFFF; // 2^40 - 1, ~1.0995e12
    const OLDER: i64 = 1_784_477_440_577;
    const NEWER: i64 = 1_784_477_500_577;
    assert!(OLDER > TRUNCATION_CEILING, "test precondition: real magnitude");
    assert!(NEWER > TRUNCATION_CEILING, "test precondition: real magnitude");

    let storage_a = make_storage();
    let storage_b = make_storage();
    let (mut eng_a, mut eng_b) = make_pair(storage_a.clone(), storage_b.clone());

    let row_id = Uuid::new_v4();

    // A sends title at the OLDER real-magnitude time; B receives.
    eng_a.enqueue(make_flww_record(row_id, &[
        ("title", TypedValue::Text("Old title".to_string())),
    ], OLDER, OLDER)).unwrap();
    eng_a.push().unwrap();
    eng_b.pull().unwrap();

    // B sends a NEWER real-magnitude title; A receives.
    eng_b.enqueue(make_flww_record(row_id, &[
        ("title", TypedValue::Text("New title from B".to_string())),
    ], NEWER, NEWER)).unwrap();
    eng_b.push().unwrap();
    let r_a = eng_a.pull().unwrap();
    assert_eq!(r_a.pulled, 1, "A must accept B's newer title");

    assert_eq!(
        read_col(&storage_a, row_id, "title").as_deref(),
        Some("New title from B"),
        "A must adopt B's newer title at real magnitude (parity vector)"
    );
}

/// B's OLDER real-magnitude column edit is delivered to A's pull queue AFTER
/// A already holds the NEWER value, so pull order is the reverse of HLC order.
/// A must keep the newer value: the column HLC gate decides, not pull order.
#[test]
fn same_column_real_magnitude_stale_inbound_does_not_overwrite_newer_local() {
    const TRUNCATION_CEILING: i64 = 0xFF_FFFF_FFFF; // 2^40 - 1, ~1.0995e12
    const OLDER: i64 = 1_784_477_440_577;
    const NEWER: i64 = 1_784_477_500_577;
    assert!(OLDER > TRUNCATION_CEILING, "test precondition: real magnitude");
    assert!(NEWER > TRUNCATION_CEILING, "test precondition: real magnitude");

    let storage_a = make_storage();
    let storage_b = make_storage();
    let (mut eng_a, mut eng_b) = make_pair(storage_a.clone(), storage_b.clone());

    let row_id = Uuid::new_v4();

    // Establish A's value at the NEWER real-magnitude time.
    eng_b.enqueue(make_flww_record(row_id, &[
        ("title", TypedValue::Text("Newer value".to_string())),
    ], NEWER, NEWER)).unwrap();
    eng_b.push().unwrap();
    eng_a.pull().unwrap();
    assert_eq!(
        read_col(&storage_a, row_id, "title").as_deref(),
        Some("Newer value"),
        "A must have the NEWER real-magnitude value"
    );

    // Now B sends a STALE version of "title" at the OLDER real-magnitude
    // time, arriving at A LAST (pull-order reversed from HLC-order).
    eng_b.enqueue(make_flww_record(row_id, &[
        ("title", TypedValue::Text("Stale value".to_string())),
    ], OLDER, OLDER)).unwrap();
    eng_b.push().unwrap();
    eng_a.pull().unwrap();

    // A must retain the NEWER value; the OLDER edit arriving last must be
    // rejected by the HLC gate — HLC-order, not pull-order.
    assert_eq!(
        read_col(&storage_a, row_id, "title").as_deref(),
        Some("Newer value"),
        "money test (Rust leg): older-HLC column edit arriving last must be rejected at real magnitude (HLC-order, not pull-order)"
    );
}
