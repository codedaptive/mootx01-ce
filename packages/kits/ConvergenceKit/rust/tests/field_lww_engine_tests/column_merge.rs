// codechi:test rit
use persistence_kit::TypedValue;
use convergence_kit::SyncEngine;
use uuid::Uuid;

use super::support::{make_flww_record, make_pair, make_storage, read_col};

// ----- column-grain apply tests ----------------------------------------------

/// Disjoint columns: peer A sends "title", peer B sends "body". After a
/// bidirectional sync cycle, each replica must have both columns.
///
/// This verifies the column-grain apply path: the merge function must apply
/// a column from the incoming record even when the local row has a different
/// (non-overlapping) column written — because each column is gated independently.
#[test]
fn disjoint_columns_both_survive_after_sync() {
    let storage_a = make_storage();
    let storage_b = make_storage();
    let (mut eng_a, mut eng_b) = make_pair(storage_a.clone(), storage_b.clone());

    let row_id = Uuid::new_v4();

    // A sends a record with only "title" at T=100.
    eng_a.enqueue(make_flww_record(row_id, &[
        ("title", TypedValue::Text("Hello from A".to_string())),
    ], 100, 100)).unwrap();
    eng_a.push().unwrap();
    let r_b = eng_b.pull().unwrap();
    assert_eq!(r_b.pulled, 1, "B must receive A's title record");
    assert_eq!(
        read_col(&storage_b, row_id, "title").as_deref(),
        Some("Hello from A"),
        "B must have A's title"
    );

    // B sends a record with only "body" at T=200.
    eng_b.enqueue(make_flww_record(row_id, &[
        ("body", TypedValue::Text("Body from B".to_string())),
    ], 200, 200)).unwrap();
    eng_b.push().unwrap();
    let r_a = eng_a.pull().unwrap();
    assert_eq!(r_a.pulled, 1, "A must receive B's body record");

    // After sync, A must have B's "body" column and B must have A's "title" column.
    assert_eq!(
        read_col(&storage_a, row_id, "body").as_deref(),
        Some("Body from B"),
        "A must have B's body after sync"
    );
    assert_eq!(
        read_col(&storage_b, row_id, "title").as_deref(),
        Some("Hello from A"),
        "B must still have A's title after sync"
    );
}

/// Same column, newer incoming HLC wins: peer A writes "title" at T=100,
/// then B writes a newer "title" at T=200. A's later pull must adopt B's value.
#[test]
fn same_column_newer_inbound_wins() {
    let storage_a = make_storage();
    let storage_b = make_storage();
    let (mut eng_a, mut eng_b) = make_pair(storage_a.clone(), storage_b.clone());

    let row_id = Uuid::new_v4();

    // A sends title at T=100; B receives.
    eng_a.enqueue(make_flww_record(row_id, &[
        ("title", TypedValue::Text("Old title".to_string())),
    ], 100, 100)).unwrap();
    eng_a.push().unwrap();
    eng_b.pull().unwrap();

    // B sends a newer title at T=200; A receives.
    eng_b.enqueue(make_flww_record(row_id, &[
        ("title", TypedValue::Text("New title from B".to_string())),
    ], 200, 200)).unwrap();
    eng_b.push().unwrap();
    let r_a = eng_a.pull().unwrap();
    assert_eq!(r_a.pulled, 1, "A must accept B's newer title");

    assert_eq!(
        read_col(&storage_a, row_id, "title").as_deref(),
        Some("New title from B"),
        "A must adopt B's newer title (T=200 > T=100)"
    );
}

/// Stale inbound does not overwrite a newer local column.
///
/// B writes "title" at T=200. Then A re-sends "title" at T=100 (stale).
/// B must not overwrite its newer value.
#[test]
fn same_column_stale_inbound_does_not_overwrite_newer_local() {
    let storage_a = make_storage();
    let storage_b = make_storage();
    let (mut eng_a, mut eng_b) = make_pair(storage_a.clone(), storage_b.clone());

    let row_id = Uuid::new_v4();

    // Establish B's value at T=200 by having A send it first, B receives.
    eng_a.enqueue(make_flww_record(row_id, &[
        ("title", TypedValue::Text("Newer value".to_string())),
    ], 200, 200)).unwrap();
    eng_a.push().unwrap();
    eng_b.pull().unwrap();
    assert_eq!(
        read_col(&storage_b, row_id, "title").as_deref(),
        Some("Newer value"),
        "B must have the T=200 value"
    );

    // Now A sends a stale version of "title" at T=100.
    eng_a.enqueue(make_flww_record(row_id, &[
        ("title", TypedValue::Text("Stale value".to_string())),
    ], 100, 100)).unwrap();
    eng_a.push().unwrap();
    eng_b.pull().unwrap();

    // B must retain the T=200 value; stale T=100 must not overwrite.
    assert_eq!(
        read_col(&storage_b, row_id, "title").as_deref(),
        Some("Newer value"),
        "stale inbound (T=100) must not overwrite B's newer local value (T=200)"
    );
}
