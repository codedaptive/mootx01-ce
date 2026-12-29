// codechi:test rit
//! Tombstones: the LastWriterWinsByHLC delete arm and the fieldLevelLWW resurrection guard.

use super::*;
use super::support::*;

// ── Tombstone-resurrection guard for fieldLevelLWW ──────────────────────
//
// `ConflictPolicy::FieldLevelLWW`'s normal-apply arm cannot distinguish
// "column never written" from "history cleared by a tombstone" using column
// HLCs alone; tombstone cleanup attempts the clear on a best-effort basis. A
// stale edit that predates a delete would look like a first-ever write and
// resurrect the row. The guard reads the row-grain tombstone HLC
// (`_fed_sync_meta.is_deleted == 1`): an edit strictly older than the
// tombstone is rejected, and an edit at or after it applies normally.
//
// The tests in this file call `apply_record`
// directly (synchronous, no observer thread), for fully deterministic HLC control with no timing dependency.

// ── LastWriterWinsByHLC delete arm under a local tombstone stamp ────────

#[test]
fn incoming_delete_over_local_tombstone_applies_and_keeps_larger_hlc() {
    let storage = gap2_make_storage();
    let row_store = storage.row_store();
    let row_id = Uuid::new_v4();
    write_fed_tombstone_hlc(
        &row_store, "items", &row_id,
        HLC { physical_time: 2000, logical_count: 0, node_id: 1 },
    ).expect("write local tombstone");
    row_store.upsert(
        "items",
        BTreeMap::from([
            ("id".to_string(), TypedValue::Uuid(row_id)),
            ("note".to_string(), TypedValue::Text("still present".to_string())),
        ]),
        &["id".to_string()],
    ).expect("insert application row");
    let synced_table = SyncedTable::new("items", "id")
        .with_conflict_policy(ConflictPolicy::LastWriterWinsByHLC);

    apply_record(&gap2_make_tombstone(row_id, 1000), &synced_table, &storage)
        .expect("apply incoming delete");

    assert!(!gap2_row_exists(&storage, row_id), "incoming delete must remove the row");
    assert_eq!(
        read_fed_tombstone_hlc(&row_store, "items", &row_id).expect("read tombstone"),
        Some(HLC { physical_time: 2000, logical_count: 0, node_id: 1 }),
    );
}

// ── Tombstone-resurrection guard for fieldLevelLWW: tests ──────────────

/// (a) A stale edit after delete must not resurrect the row.
#[test]
fn gap2_stale_edit_after_tombstone_does_not_resurrect() {
    let storage = gap2_make_storage();
    let synced_table = gap2_synced_table();
    let row_id = Uuid::new_v4();

    apply_record(&gap2_make_upsert(row_id, "original", 100), &synced_table, &storage)
        .expect("seed upsert must succeed");
    apply_record(&gap2_make_tombstone(row_id, 200), &synced_table, &storage)
        .expect("tombstone must succeed");
    assert!(!gap2_row_exists(&storage, row_id), "row must be deleted after the tombstone");

    // A stale edit at T=150 (< tombstone T=200) arrives late.
    apply_record(&gap2_make_upsert(row_id, "STALE-MUST-NOT-RESURRECT", 150), &synced_table, &storage)
        .expect("apply_record must not error even when rejecting");

    assert!(
        !gap2_row_exists(&storage, row_id),
        "stale edit predating the tombstone must NOT resurrect the row (money test)"
    );
}

/// (b) LEGITIMATE fresh edit after delete — MUST resurrect (guard against
/// over-rejecting).
#[test]
fn gap2_fresh_edit_after_tombstone_resurrects_correctly() {
    let storage = gap2_make_storage();
    let synced_table = gap2_synced_table();
    let row_id = Uuid::new_v4();

    apply_record(&gap2_make_upsert(row_id, "original", 100), &synced_table, &storage)
        .expect("seed upsert must succeed");
    apply_record(&gap2_make_tombstone(row_id, 200), &synced_table, &storage)
        .expect("tombstone must succeed");
    assert!(!gap2_row_exists(&storage, row_id), "row must be deleted after the tombstone");

    // A genuinely NEW edit at T=300 (> tombstone T=200) — a legitimate
    // post-delete revival.
    apply_record(&gap2_make_upsert(row_id, "LEGITIMATE-REVIVAL", 300), &synced_table, &storage)
        .expect("resurrection upsert must succeed");

    assert!(gap2_row_exists(&storage, row_id), "edit newer than the tombstone must resurrect the row");
    assert_eq!(
        gap2_row_note(&storage, row_id).as_deref(),
        Some("LEGITIMATE-REVIVAL"),
        "resurrected row must carry the new edit's value"
    );
}

/// (c) Order independence: the same two records, applied in opposite order
/// on two independent estates, must converge to the same (deleted) state.
#[test]
fn gap2_order_independence_converges_to_deleted_state() {
    let synced_table = gap2_synced_table();
    let row_id = Uuid::new_v4();

    // Estate A: edit@50 then tombstone@100 (expected order).
    let storage_a = gap2_make_storage();
    apply_record(&gap2_make_upsert(row_id, "v1", 50), &synced_table, &storage_a)
        .expect("estate A upsert must succeed");
    apply_record(&gap2_make_tombstone(row_id, 100), &synced_table, &storage_a)
        .expect("estate A tombstone must succeed");

    // Estate B: the SAME two records in the OPPOSITE order.
    let storage_b = gap2_make_storage();
    apply_record(&gap2_make_tombstone(row_id, 100), &synced_table, &storage_b)
        .expect("estate B tombstone must succeed");
    apply_record(&gap2_make_upsert(row_id, "v1", 50), &synced_table, &storage_b)
        .expect("estate B stale upsert must not error even when rejected");

    assert!(!gap2_row_exists(&storage_a, row_id), "estate A (edit-then-tombstone order) must converge to deleted");
    assert!(!gap2_row_exists(&storage_b, row_id), "estate B (tombstone-then-edit order) must converge to deleted");
}
