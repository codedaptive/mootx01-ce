// codechi:test rit
use persistence_kit::TypedValue;
use convergence_kit::SyncEngine;
use uuid::Uuid;

use super::support::{make_delete_record, make_flww_record, make_pair, make_storage, row_exists};

/// Tombstone loses when a local column was written after the delete.
///
/// B receives a "title" write at T=200. Then B receives a delete at T=100.
/// Because the delete HLC (T=100) is less than the local "title" column HLC
/// (T=200), the row must be preserved (edit-beats-delete).
#[test]
fn tombstone_loses_when_column_newer_than_delete() {
    let storage_a = make_storage();
    let storage_b = make_storage();
    let (mut eng_a, mut eng_b) = make_pair(storage_a.clone(), storage_b.clone());

    let row_id = Uuid::new_v4();

    // Establish B's column write at T=200.
    eng_a.enqueue(make_flww_record(row_id, &[
        ("title", TypedValue::Text("Keep me".to_string())),
    ], 200, 200)).unwrap();
    eng_a.push().unwrap();
    eng_b.pull().unwrap();
    assert!(row_exists(&storage_b, row_id), "row must exist before tombstone");

    // Send a stale delete at T=100 — older than the T=200 column write.
    // edit-beats-delete: tombstone must lose.
    eng_a.enqueue(make_delete_record(row_id, 100)).unwrap();
    eng_a.push().unwrap();
    eng_b.pull().unwrap();

    assert!(
        row_exists(&storage_b, row_id),
        "stale tombstone (T=100) must not delete a row whose column was written at T=200"
    );
}

/// Tombstone wins when the delete HLC is >= all local column HLCs.
///
/// B receives "title" at T=100. Then B receives a delete at T=200 (>= T=100).
/// Tombstone must hard-delete the row.
#[test]
fn tombstone_wins_when_delete_hlc_ge_all_columns() {
    let storage_a = make_storage();
    let storage_b = make_storage();
    let (mut eng_a, mut eng_b) = make_pair(storage_a.clone(), storage_b.clone());

    let row_id = Uuid::new_v4();

    // Establish B's column write at T=100.
    eng_a.enqueue(make_flww_record(row_id, &[
        ("title", TypedValue::Text("Delete me".to_string())),
    ], 100, 100)).unwrap();
    eng_a.push().unwrap();
    eng_b.pull().unwrap();
    assert!(row_exists(&storage_b, row_id), "row must exist before tombstone");

    // Send a newer delete at T=200 (>= T=100 column write).
    // Tombstone wins; row must be hard-deleted.
    eng_a.enqueue(make_delete_record(row_id, 200)).unwrap();
    eng_a.push().unwrap();
    eng_b.pull().unwrap();

    assert!(
        !row_exists(&storage_b, row_id),
        "tombstone (T=200) must hard-delete row whose column was last written at T=100"
    );
}
