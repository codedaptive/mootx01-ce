// codechi:test zit
//! An indexed delete agrees with the scan on count, remaining rows and notifications.

use super::scan_comparison::{Notices, assert_agrees_with_scan};
use super::support::{IKV, KV, LOG, NKV, TF, UKV, eq, ikv_store, kv_store, nkv_store, numbered, termfreqs_store, text, ukv_store};
use super::table_fixtures::{log_store, upper, uuids};
use crate::predicate::StoragePredicate;
use crate::types::{Column, TypedValue};
use uuid::Uuid;

// ─────────────────────────────────────────────────────────────────
// Result equivalence with the scan (indexable predicate vs Or of it)
// ─────────────────────────────────────────────────────────────────

#[test]
fn t2a_text_key_indexed_and_scanned_deletes_agree() {
    let removed = assert_agrees_with_scan(
        || kv_store(&numbered(8)),
        KV,
        eq(KV, "id", text("k3")),
        Notices::InOrder,
    );
    assert_eq!(removed, 1);
}

#[test]
fn t2b_uuid_key_deleted_by_uppercase_text_operand_agrees() {
    let ids = uuids(4);
    let target = upper(ids[2]);
    let removed = assert_agrees_with_scan(
        || ukv_store(&ids),
        UKV,
        eq(UKV, "id", text(&target)),
        Notices::InOrder,
    );
    assert_eq!(removed, 1, "a Uuid key matches its uppercase text, as the scan does");
}

#[test]
fn t2b_text_key_holding_uppercase_uuid_deleted_by_uuid_operand_agrees() {
    let ids = uuids(4);
    let texts: Vec<String> = ids.iter().map(|id| upper(*id)).collect();
    let removed = assert_agrees_with_scan(
        || kv_store(&texts),
        KV,
        eq(KV, "id", TypedValue::Uuid(ids[1])),
        Notices::InOrder,
    );
    assert_eq!(
        removed, 1,
        "a Uuid operand matches a text key holding its uppercase spelling, as the scan does"
    );
}

#[test]
fn t2c_lowercase_uuid_text_key_is_not_matched_by_uuid_operand() {
    // The hex digits include letters, so the lowercase and uppercase spellings differ.
    let target = Uuid::from_u128(0xB000);
    // Uuid's Display is lowercase. A Uuid operand compares against the uppercase
    // spelling, so this lowercase text key does not match it.
    let keys = vec![target.to_string(), upper(Uuid::from_u128(0xB001))];
    let removed = assert_agrees_with_scan(
        || kv_store(&keys),
        KV,
        eq(KV, "id", TypedValue::Uuid(target)),
        Notices::InOrder,
    );
    assert_eq!(removed, 0, "the lowercase spelling is a different key from the uppercase one");
}

#[test]
fn t2d_int_key_delete_agrees() {
    let removed = assert_agrees_with_scan(
        ikv_store,
        IKV,
        eq(IKV, "id", TypedValue::Int(3)),
        Notices::AsSet,
    );
    assert_eq!(removed, 1);
}

#[test]
fn t2e_in_list_with_null_and_text_agrees_with_scan() {
    // Three-valued logic (S-233): a NULL member never matches, and on the
    // NULL-keyed row the In is UNKNOWN, so only k2 is removed. The index and the
    // scan must agree on that.
    let predicate = StoragePredicate::In(
        Column::new(NKV, "id"),
        vec![TypedValue::Null, text("k2")],
    );
    let removed = assert_agrees_with_scan(nkv_store, NKV, predicate, Notices::AsSet);
    assert_eq!(removed, 1, "only the key k2; the NULL-keyed row is UNKNOWN");
}

#[test]
fn t2e_equality_to_null_agrees_with_scan() {
    // Three-valued logic (S-233): Eq to NULL is UNKNOWN on every row, the
    // NULL-keyed row included, so nothing is removed by the index or the scan.
    let removed = assert_agrees_with_scan(
        nkv_store,
        NKV,
        eq(NKV, "id", TypedValue::Null),
        Notices::AsSet,
    );
    assert_eq!(removed, 0, "Eq to NULL removes no row");
}

#[test]
fn t2f_in_with_empty_list_removes_nothing() {
    let predicate = StoragePredicate::In(Column::new(KV, "id"), Vec::new());
    let removed = assert_agrees_with_scan(
        || kv_store(&numbered(8)),
        KV,
        predicate,
        Notices::InOrder,
    );
    assert_eq!(removed, 0);
}

#[test]
fn t2g_keyless_table_delete_on_a_column_agrees_with_scan() {
    let removed = assert_agrees_with_scan(
        log_store,
        LOG,
        eq(LOG, "tag", text("a")),
        Notices::AsSet,
    );
    assert_eq!(removed, 3);
}

#[test]
fn t2h_composite_key_duplicate_values_are_both_removed() {
    // Composite-key rows take a fresh storage slot per insert, so two rows may
    // hold the same (term, item_id).
    let pairs = [("t0", "i0"), ("t0", "i0"), ("t0", "i1"), ("t1", "i0")];
    let predicate = StoragePredicate::And(vec![
        eq(TF, "term", text("t0")),
        eq(TF, "item_id", text("i0")),
    ]);
    let removed = assert_agrees_with_scan(
        || termfreqs_store(&pairs),
        TF,
        predicate,
        Notices::AsSet,
    );
    assert_eq!(removed, 2, "both rows holding (t0, i0) are removed");
}

#[test]
fn t2i_multi_row_delete_notices_arrive_in_key_order() {
    let predicate = StoragePredicate::In(
        Column::new(KV, "id"),
        vec![text("k5"), text("k1"), text("k3"), text("k6")],
    );
    let removed = assert_agrees_with_scan(
        || kv_store(&numbered(8)),
        KV,
        predicate,
        Notices::InOrder,
    );
    assert_eq!(removed, 4);
}
