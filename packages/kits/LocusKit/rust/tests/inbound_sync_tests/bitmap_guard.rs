// codechi:test rit
//! Device-local bits 27 to 29 at the seam: an unreadable bitmap type is refused, changed content or kind owes the
//! work again, and a write inside a transaction passes the same seam.

use locus_kit::drawer_operational::DrawerFeatureFlags as Flags;
use locus_kit::inbound_sync::DRAWER_MASK;
use persistence_kit::*;

use super::support::{minimal, row, stored};

// Minimal tables (the guard's own behaviour), on SQLite so storage
// coercion is real.

#[test]
fn an_unreadable_bitmap_type_is_refused_on_both_tables_and_paths_naming_no_value() {
    let secret = "7340032-peer-value";
    for value in [TypedValue::Text(secret.into()), TypedValue::Float(DRAWER_MASK as f64), TypedValue::Null] {
        let m = minimal();
        for table in ["drawers", "kg_facts"] {
            let mut values = row(Some("hello"), Some(value.clone()));
            if table == "kg_facts" { values.remove("content"); }
            let upsert = m.seam.row_store().upsert_sync(table, values.clone(), &["id".into()]);
            let insert = m.seam.row_store().insert_sync(table, values);
            for result in [upsert, insert] {
                match result {
                    Err(error @ StorageError::TypeMismatch { .. }) =>
                        assert!(!format!("{error:?} {error}").contains(secret), "the refusal names the type, never the value"),
                    other => panic!("{table} {value:?}: {other:?}"),
                }
            }
            assert_eq!(stored(&m, table), None, "{table}: nothing was stored");
        }
        // An owed row whose content changes, sent with an unreadable type.
        m.base.row_store().insert("drawers", row(Some("old"), Some(TypedValue::Bitmap(0)))).unwrap();
        assert!(m.seam.row_store().upsert_sync("drawers", row(Some("new"), Some(value.clone())), &["id".into()]).is_err());
        assert_eq!(stored(&m, "drawers").map(|b| b & DRAWER_MASK), Some(0), "the owed row stays owed");
    }
    let m = minimal();
    m.seam.row_store().upsert_sync("drawers", row(Some("hello"), Some(TypedValue::Bitmap(DRAWER_MASK))), &["id".into()]).unwrap();
    assert_eq!(stored(&m, "drawers").map(|b| b & DRAWER_MASK), Some(0), "a readable new row arrives owed");
}

#[test]
fn changed_content_without_bits_clears_the_stored_bits_27_to_29() {
    let m = minimal();
    let other = 1i64 << 26;
    let held = Flags::SPAN_INDEXED | Flags::FACTS_EXTRACTED;
    m.base.row_store().insert("drawers", row(Some("old"), Some(TypedValue::Bitmap(held | other)))).unwrap();
    m.seam.row_store().upsert_sync("drawers", row(Some("old"), None), &["id".into()]).unwrap();
    assert_eq!(stored(&m, "drawers").map(|b| b & DRAWER_MASK), Some(held), "same content: the stored bits stay");
    m.seam.row_store().upsert_sync("drawers", row(Some("NEW CONTENT"), None), &["id".into()]).unwrap();
    assert_eq!(stored(&m, "drawers"), Some(other), "changed content owes the work again; other bits stay");
}

#[test]
fn a_sent_bitmap_keeps_this_devices_bits_for_the_same_content_and_kind_and_its_own_type() {
    let m = minimal();
    m.base.row_store().insert("drawers", row(Some("same"), Some(TypedValue::Bitmap(Flags::SPAN_INDEXED)))).unwrap();
    let peer = Flags::FACTS_EXTRACTED | Flags::FACTS_REJECTED | (1 << 26);
    m.seam.row_store().upsert_sync("drawers", row(Some("same"), Some(TypedValue::Int(peer))), &["id".into()]).unwrap();
    assert_eq!(stored(&m, "drawers"), Some(Flags::SPAN_INDEXED | (1 << 26)), "this device's bits, the peer's other bits");
    m.seam.row_store().upsert_sync("drawers", row(Some("same"), Some(TypedValue::Int(peer | (2 << 6)))), &["id".into()]).unwrap();
    assert_eq!(stored(&m, "drawers").map(|b| b & DRAWER_MASK), Some(0), "changed kind owes the work again");
}

#[test]
fn a_write_inside_a_transaction_passes_the_same_seam() {
    let m = minimal();
    m.seam.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().upsert_sync("drawers", row(Some("hello"), Some(TypedValue::Bitmap(DRAWER_MASK))), &["id".into()]).map(|_| ())
    }).unwrap();
    assert_eq!(stored(&m, "drawers").map(|b| b & DRAWER_MASK), Some(0));
}
