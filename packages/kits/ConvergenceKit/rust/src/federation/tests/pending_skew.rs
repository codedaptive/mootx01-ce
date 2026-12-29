// codechi:test rit
//! `_fed_pending_skew`: entry ids, received_at, re-delivery and eviction order.

use super::*;
use super::support::*;

// ── _fed_pending_skew: entry id, received_at, re-delivery, eviction ──

/// Golden entry ids: FNV-1a-128 over UTF-8(table) || 0x00 || row key
/// (RFC 4122 bytes) || HLC wire bytes, with the version-8 and variant bits set.
/// The Swift `PendingSkewQueue.entryID(for:)` pins the same three values.
#[test]
fn entry_id_matches_golden_vectors() {
    let row = Uuid::parse_str("11111111-2222-3333-4444-555555555555").expect("row key");
    let vectors = [
        ("items", 1, "1DAA3EFD-0832-86AA-9E51-25585D6D486D"), // G1
        ("items", 2, "1DB1B2B2-1432-86AA-9E51-255AA84539DE"), // G2: node 2
        ("notes", 1, "7E16BFC2-339B-8C53-A866-9CF5DE6BBD8A"), // G3: table notes
    ];
    for (table, node_id, expected) in vectors {
        let record = SyncRecord::new_tombstone(table, row,
            HLC { physical_time: 1000, logical_count: 0, node_id }, 1, "skew-id-kit");
        let expected = Uuid::parse_str(expected).expect("golden id");
        assert_eq!(fed_skew_entry_id(&record), expected,
            "{table} node {node_id}: the entry id must match the golden vector");
    }
}

/// `received_at` is the `now_ms` the caller passes, as ISO8601 UTC, and the
/// primary key is the deterministic entry id. No clock read is involved.
#[test]
fn enqueue_stores_injected_now_and_entry_id() {
    let storage = make_skew_storage();
    let row_store = storage.row_store();
    let record = skew_record(Uuid::from_u128(7), 1);
    fed_skew_enqueue(&row_store, &record, SKEW_NOW_MS).expect("enqueue");
    let rows = skew_rows(&row_store);
    assert_eq!(rows.len(), 1, "one held entry");
    assert_eq!(text_of(&rows[0], "received_at"), "2026-01-01T00:00:00Z",
        "received_at is now_ms as ISO8601 UTC");
    match rows[0].get("id") {
        Some(TypedValue::Uuid(u)) => assert_eq!(*u, fed_skew_entry_id(&record),
            "the primary key is the entry id"),
        _ => panic!("id is not a uuid"),
    }
}

/// Re-delivering a held record upserts the same entry: the count stays at one
/// and `received_at` moves to the later `now_ms`.
#[test]
fn redelivery_upserts_one_row() {
    let storage = make_skew_storage();
    let row_store = storage.row_store();
    let record = skew_record(Uuid::from_u128(7), 1);
    fed_skew_enqueue(&row_store, &record, SKEW_NOW_MS).expect("first delivery");
    fed_skew_enqueue(&row_store, &record, SKEW_NOW_MS + 60_000).expect("re-delivery");
    let rows = skew_rows(&row_store);
    assert_eq!(rows.len(), 1, "the same record re-delivered holds one entry");
    assert_eq!(text_of(&rows[0], "received_at"), "2026-01-01T00:01:00Z",
        "received_at becomes the later now");
}

/// Eviction at the cap does not depend on arrival order. Insert
/// `FED_SKEW_QUEUE_CAP + 1` entries that share one `received_at`, once in
/// ascending order and once in reverse, into two fresh stores. The surviving ids
/// must match, and the evicted entry must be the smallest entry id: that is the
/// tie-break `received_at` ASC, then id ASC. The in-memory store takes
/// `FED_SKEW_QUEUE_CAP + 1` inserts, so the test uses the production cap and
/// no cap parameter.
#[test]
fn eviction_order_is_reproducible() {
    let keys: Vec<Uuid> = (1..=(FED_SKEW_QUEUE_CAP + 1) as u128).map(Uuid::from_u128).collect();

    let forward = make_skew_storage();
    let forward_rows = forward.row_store();
    for key in &keys {
        fed_skew_enqueue(&forward_rows, &skew_record(*key, 1), SKEW_NOW_MS).expect("forward enqueue");
    }

    let reverse = make_skew_storage();
    let reverse_rows = reverse.row_store();
    for key in keys.iter().rev() {
        fed_skew_enqueue(&reverse_rows, &skew_record(*key, 1), SKEW_NOW_MS).expect("reverse enqueue");
    }

    let survivors = |row_store: &Arc<dyn RowStore>| -> BTreeSet<Uuid> {
        skew_rows(row_store).iter().map(|row| match row.get("id") {
            Some(TypedValue::Uuid(u)) => *u,
            _ => panic!("id is not a uuid"),
        }).collect()
    };
    let forward_survivors = survivors(&forward_rows);
    assert_eq!(forward_survivors, survivors(&reverse_rows),
        "arrival order must not decide which entries survive");

    let mut entry_ids: Vec<Uuid> = keys.iter().map(|k| fed_skew_entry_id(&skew_record(*k, 1))).collect();
    entry_ids.sort();
    let expected: BTreeSet<Uuid> = entry_ids[1..].iter().copied().collect();
    assert_eq!(forward_survivors.len(), FED_SKEW_QUEUE_CAP, "the queue is held at the cap");
    assert_eq!(forward_survivors, expected,
        "the smallest entry id is the one evicted");
}
